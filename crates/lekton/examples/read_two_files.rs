//! Reads two files into one document. Both call their only blank node `_:b0`, and the document has two nodes, because a
//! merge keeps the nodes of the files apart.
//!
//! ```text
//! 2 people
//! ```

use lekton::{
    nquads,
    rdf::{Document, Pattern},
};
use std::{env, fs, process};

fn main() -> anyhow::Result<()> {
    let folder = env::temp_dir().join(format!("lekton-{}", process::id()));
    // Fails if the folder exists, because others can write to the temporary folder and could have put links in it.
    fs::create_dir(&folder)?;
    let (first, second) = (folder.join("first.nq"), folder.join("second.nq"));
    fs::write(&first, "_:b0 <http://xmlns.com/foaf/0.1/name> \"Alice\" .\n")?;
    fs::write(&second, "_:b0 <http://xmlns.com/foaf/0.1/name> \"Bob\" .\n")?;

    let mut document = Document::new();
    for file in [first, second] {
        let text = fs::read_to_string(file)?;
        document.merge(&nquads::parse(&text)?)?;
    }
    fs::remove_dir_all(folder)?;

    println!("{} people", document.subjects(Pattern::ANY).count());
    Ok(())
}
