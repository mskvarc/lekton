//! How do I find the cheapest offer?
//!
//! You need this whenever you sort or compare numbers. A literal holds its text, such as `19.90`, and `lexical` returns it.
//! Turn the text into a number before you compare. That also works if one shop writes a plain string and the other one an
//! `xsd:decimal`.
//!
//! Don't compare the texts or the ids. As text, `9.90` comes after `19.90`, because `9` comes after `1`. The order of the
//! ids has nothing to do with the values.

use lekton::{
    nquads,
    rdf::{Document, Pattern, TermId},
};
use std::error::Error;

/// Two offers for a lamp.
const PRODUCTS: &str = r#"
<http://example.org/lamp> <https://schema.org/offers> _:a .
<http://example.org/lamp> <https://schema.org/offers> _:b .
_:a <https://schema.org/price> "19.90" .
_:b <https://schema.org/price> "9.90"^^<http://www.w3.org/2001/XMLSchema#decimal> .
"#;

/// The prices of all offers for a product, as they are written.
fn prices<'a>(products: &'a Document, product: &str) -> Option<Vec<(TermId, &'a str)>> {
    let product = products.get_iri(product)?;
    let has_offer = products.get_iri("https://schema.org/offers")?;
    let has_price = products.get_iri("https://schema.org/price")?;

    let mut prices = Vec::new();
    for offer in products.objects(Pattern::ANY.subject(product).predicate(has_offer)) {
        for price in products.objects(Pattern::ANY.subject(offer).predicate(has_price)) {
            prices.push((offer, products.resolve(price)?.as_literal()?.lexical()));
        }
    }
    Some(prices)
}

fn main() -> Result<(), Box<dyn Error>> {
    let products = nquads::parse(PRODUCTS)?;
    let prices = prices(&products, "http://example.org/lamp").ok_or("there is no offer")?;

    // An `f64` is enough to find the lowest price. To calculate with money, use a decimal type.
    let mut cheapest: Option<(TermId, f64)> = None;
    for (offer, price) in &prices {
        let price: f64 = price.parse()?;
        if cheapest.is_none_or(|(_, lowest)| price < lowest) {
            cheapest = Some((*offer, price));
        }
    }
    let (offer, price) = cheapest.ok_or("there is no price")?;
    assert_eq!(Some(offer), products.get_blank("b"));
    println!("{} costs {price:.2}", offer.display(&products));

    let lowest_text = prices.iter().map(|(_, price)| *price).min();
    assert_eq!(lowest_text, Some("19.90"));
    Ok(())
}
