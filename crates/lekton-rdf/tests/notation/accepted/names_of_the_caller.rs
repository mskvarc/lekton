const datatype: u8 = 1;
const language: u8 = 1;
const error: u8 = 1;
static document: u8 = 1;
static dictionary: u8 = 1;
static scope: u8 = 1;

fn main() {
    let mut whole = lekton_rdf::Document::new();
    let _ = lekton_rdf::triple!(&mut whole; _:a <"http://e/p"> "x"^^<"http://e/d">);
    let _ = lekton_rdf::quad!(&mut whole; _:a <"http://e/p"> "x"@en _:g);
    let mut terms = lekton_rdf::Dictionary::new();
    let mut labels = lekton_rdf::BlankScope::new();
    let _ = lekton_rdf::triple!(&mut terms, &mut labels; _:a <"http://e/p"> "x"@en);
    let _ = lekton_rdf::quad!(&mut terms, &mut labels; _:a <"http://e/p"> "x"^^<"http://e/d"> _:g);
    assert_eq!([datatype, language, error, document, dictionary, scope], [1; 6]);
}
