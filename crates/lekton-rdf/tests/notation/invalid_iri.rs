fn main() {
    let mut document = lekton_rdf::Document::new();
    let _ = lekton_rdf::triple!(&mut document; <"http://example.com/a b"> <"http://e/p"> _:o);
}
