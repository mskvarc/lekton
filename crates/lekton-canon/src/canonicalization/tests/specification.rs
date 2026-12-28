//! RDFC-1.0 written step by step as sections 4.4 to 4.8 have it, on texts and with recursion.
//!
//! The specification leaves two decisions open. It does not say in which order the permutations of step 5.4 of section
//! 4.8.3 come, nor in which order equal hashes are taken in step 5.3 of section 4.4.3. This version takes every way.

use crate::HashAlgorithm;
use alloc::{
    borrow::ToOwned,
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec,
    vec::Vec,
};
use sha2::{Digest, Sha256, Sha384, Sha512};

/// A statement, whose terms are written as in canonical N-Quads. The label of a blank node begins with `_:`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Statement {
    /// The subject.
    pub(super) subject: String,
    /// The predicate.
    pub(super) predicate: String,
    /// The object.
    pub(super) object: String,
    /// The graph name, or `None` for the default graph.
    pub(super) graph: Option<String>,
}

impl Statement {
    /// The terms that can be blank nodes, each with the letter of its position.
    fn components(&self) -> impl Iterator<Item = (&str, &str)> {
        let graph = self.graph.as_deref().map(|name| ("g", name));
        [("s", self.subject.as_str()), ("o", self.object.as_str())].into_iter().chain(graph)
    }

    /// The canonical N-Quads line, with the blank nodes that `label` writes.
    pub(super) fn line(&self, label: impl Fn(&str) -> String) -> String {
        let term = |text: &str| if text.starts_with("_:") { label(text) } else { text.to_owned() };
        let graph = self.graph.as_deref().map(|name| format!("{} ", term(name))).unwrap_or_default();
        format!("{} {} {} {graph}.\n", term(&self.subject), self.predicate, term(&self.object))
    }
}

/// An identifier issuer, as the nodes in the order in which they got their identifiers.
pub(super) type Issuer = Vec<String>;

/// The identifier that an issuer gave a node.
fn issued(issuer: &Issuer, prefix: &str, node: &str) -> Option<String> {
    let number = issuer.iter().position(|other| other == node)?;
    Some(format!("_:{prefix}{number}"))
}

/// The Issue Identifier algorithm (section 4.5).
fn issue(issuer: &mut Issuer, node: &str) {
    if !issuer.iter().any(|other| other == node) {
        issuer.push(node.to_owned());
    }
}

/// The hash of a text as lowercase hexadecimal digits.
fn hash(algorithm: HashAlgorithm, text: &str) -> String {
    let bytes = match algorithm {
        HashAlgorithm::Sha256 => Sha256::digest(text).to_vec(),
        HashAlgorithm::Sha384 => Sha384::digest(text).to_vec(),
        HashAlgorithm::Sha512 => Sha512::digest(text).to_vec(),
    };
    let digits: Vec<String> = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    digits.concat()
}

/// Every order of a list.
fn permutations(items: &[String]) -> Vec<Vec<String>> {
    let Some((first, rest)) = items.split_first() else {
        return vec![vec![]];
    };
    let mut orders = Vec::new();
    for order in permutations(rest) {
        for place in 0..=order.len() {
            let mut order = order.clone();
            order.insert(place, first.clone());
            orders.push(order);
        }
    }
    orders
}

/// The canonicalization state (section 4.2).
struct State {
    /// The hash function.
    algorithm: HashAlgorithm,
    /// The blank node to quads map.
    mentions: BTreeMap<String, BTreeSet<Statement>>,
    /// The canonical issuer.
    canonical: Issuer,
}

/// What one run of the Hash N-Degree Quads algorithm can return, each a hash and an issuer.
pub(super) type Results = BTreeSet<(String, Issuer)>;

impl State {
    /// The Hash First Degree Quads algorithm (section 4.6).
    fn hash_first_degree_quads(&self, node: &str) -> String {
        let label = |other: &str| if other == node { "_:a" } else { "_:z" }.to_owned();
        let mut lines: Vec<String> = self.mentions[node].iter().map(|statement| statement.line(label)).collect();
        lines.sort_unstable();
        hash(self.algorithm, &lines.concat())
    }

    /// The identifier of a node, canonical or temporary.
    fn identifier(&self, node: &str, issuer: &Issuer) -> Option<String> {
        issued(&self.canonical, "c14n", node).or_else(|| issued(issuer, "b", node))
    }

    /// The Hash Related Blank Node algorithm (section 4.7).
    fn hash_related_blank_node(&self, related: &str, statement: &Statement, issuer: &Issuer, position: &str) -> String {
        let predicate = if position == "g" { "" } else { &statement.predicate };
        let identifier = self.identifier(related, issuer).unwrap_or_else(|| self.hash_first_degree_quads(related));
        hash(self.algorithm, &format!("{position}{predicate}{identifier}"))
    }

    /// The Hash N-Degree Quads algorithm (section 4.8).
    fn hash_n_degree_quads(&self, node: &str, issuer: &Issuer) -> Results {
        let mut related: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for statement in &self.mentions[node] {
            for (position, other) in statement.components().filter(|(_, term)| term.starts_with("_:") && *term != node) {
                let hash = self.hash_related_blank_node(other, statement, issuer, position);
                related.entry(hash).or_default().push(other.to_owned());
            }
        }
        // Step 5, for each data to hash and issuer that the steps before can have led to.
        let mut states: Results = [(String::new(), issuer.clone())].into();
        for (related_hash, list) in related {
            states = states
                .iter()
                .flat_map(|(data, issuer)| {
                    let paths = self.least_paths(&list, issuer).into_iter();
                    paths.map(|(path, issuer)| (format!("{data}{related_hash}{path}"), issuer)).collect::<Results>()
                })
                .collect();
        }
        states.into_iter().map(|(data, issuer)| (hash(self.algorithm, &data), issuer)).collect()
    }

    /// Every chosen path and chosen issuer that step 5.4 can end with.
    fn least_paths(&self, list: &[String], issuer: &Issuer) -> Results {
        let results: Vec<Results> = permutations(list).iter().map(|order| self.paths(order, issuer)).collect();
        // A path is chosen if every other permutation can have led to one that is no less.
        let limit = results.iter().filter_map(|paths| paths.last()).map(|(path, _)| path.clone()).min().unwrap();
        results.into_iter().flatten().filter(|(path, _)| *path <= limit).collect()
    }

    /// The paths of one permutation (steps 5.4.1 to 5.4.5). The steps that end a permutation early are left out.
    fn paths(&self, order: &[String], issuer: &Issuer) -> Results {
        let mut issuer = issuer.clone();
        let mut path = String::new();
        let mut recursion = Vec::new();
        for related in order {
            if issued(&self.canonical, "c14n", related).is_none() {
                if issued(&issuer, "b", related).is_none() {
                    recursion.push(related);
                }
                issue(&mut issuer, related);
            }
            path.push_str(&self.identifier(related, &issuer).unwrap());
        }
        let mut states: Results = [(path, issuer)].into();
        for related in recursion {
            states = states
                .iter()
                .flat_map(|(path, issuer)| {
                    let identifier = self.identifier(related, issuer).unwrap();
                    let results = self.hash_n_degree_quads(related, issuer).into_iter();
                    results
                        .map(|(hash, issuer)| (format!("{path}{identifier}<{hash}>"), issuer))
                        .collect::<Results>()
                })
                .collect();
        }
        states
    }

    /// Step 5 of section 4.4.3 for the lists that are left, in every way.
    fn finish(mut self, lists: &[Vec<String>], forms: &mut BTreeSet<Issuer>) {
        let Some((list, rest)) = lists.split_first() else {
            forms.insert(self.canonical);
            return;
        };
        // Each way to run step 5.2, as the results of the nodes in turn.
        let mut ways: Vec<Vec<(String, Issuer)>> = vec![vec![]];
        for node in list.iter().filter(|node| issued(&self.canonical, "c14n", node).is_none()) {
            let results = self.hash_n_degree_quads(node, &vec![node.clone()]);
            ways = ways
                .iter()
                .flat_map(|way| results.iter().map(|result| way.iter().chain([result]).cloned().collect()))
                .collect();
        }
        let mut issuers = BTreeSet::new();
        for mut way in ways {
            way.sort_unstable();
            issuers.extend(
                way.chunk_by(|(one, _), (next, _)| one == next)
                    .fold(BTreeSet::from([self.canonical.clone()]), |canonical, equal| {
                        let results: Vec<&Issuer> = equal.iter().map(|(_, issuer)| issuer).collect();
                        canonical.into_iter().flat_map(|canonical| issue_in_every_order(&canonical, &results)).collect()
                    }),
            );
        }
        for canonical in issuers {
            self.canonical = canonical;
            let next = State {
                algorithm: self.algorithm,
                mentions: self.mentions.clone(),
                canonical: self.canonical.clone(),
            };
            next.finish(rest, forms);
        }
    }
}

/// What the canonical issuer can be after step 5.3 for results with equal hashes.
fn issue_in_every_order(canonical: &Issuer, results: &[&Issuer]) -> BTreeSet<Issuer> {
    // A result whose nodes have identifiers changes nothing, so its place in the order does not matter.
    let is_new = |result: &&Issuer| result.iter().any(|node| !canonical.contains(node));
    let left: Vec<&Issuer> = results.iter().copied().filter(is_new).collect();
    if left.is_empty() {
        return [canonical.clone()].into();
    }
    left.iter()
        .flat_map(|first| {
            let mut canonical = canonical.clone();
            first.iter().for_each(|node| issue(&mut canonical, node));
            issue_in_every_order(&canonical, &left)
        })
        .collect()
}

/// The state after step 4 of section 4.4.3, and the lists of nodes that share a first degree hash, by hash.
fn first_steps(statements: &[Statement], algorithm: HashAlgorithm) -> (State, Vec<Vec<String>>) {
    let mut mentions: BTreeMap<String, BTreeSet<Statement>> = BTreeMap::new();
    for statement in statements {
        for (_, node) in statement.components().filter(|(_, term)| term.starts_with("_:")) {
            mentions.entry(node.to_owned()).or_default().insert(statement.clone());
        }
    }
    let mut state = State {
        algorithm,
        mentions,
        canonical: Issuer::new(),
    };
    let mut nodes_by_hash: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in state.mentions.keys() {
        nodes_by_hash.entry(state.hash_first_degree_quads(node)).or_default().push(node.clone());
    }
    for list in nodes_by_hash.values().filter(|list| list.len() == 1) {
        issue(&mut state.canonical, &list[0]);
    }
    let lists = nodes_by_hash.into_values().filter(|list| list.len() > 1).collect();
    (state, lists)
}

/// What the Hash N-Degree Quads algorithm can give for each node that shares its first degree hash, by label.
pub(super) fn n_degree_results(statements: &[Statement], algorithm: HashAlgorithm) -> BTreeMap<String, Results> {
    let (state, lists) = first_steps(statements, algorithm);
    let result = |node: String| {
        let results = state.hash_n_degree_quads(&node, &vec![node.clone()]);
        (node, results)
    };
    lists.into_iter().flatten().map(result).collect()
}

/// Every canonical form that RDFC-1.0 allows for a dataset (section 4.4.3).
pub(super) fn canonical_forms(statements: &[Statement], algorithm: HashAlgorithm) -> BTreeSet<String> {
    let (state, lists) = first_steps(statements, algorithm);
    let mut issuers = BTreeSet::new();
    state.finish(&lists, &mut issuers);
    let form = |issuer: &Issuer| {
        let label = |node: &str| issued(issuer, "c14n", node).unwrap();
        let lines: BTreeSet<String> = statements.iter().map(|statement| statement.line(label)).collect();
        lines.into_iter().collect()
    };
    issuers.iter().map(form).collect()
}
