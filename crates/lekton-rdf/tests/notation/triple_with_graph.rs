fn main() {
    let mut document = lekton_rdf::Document::new();
    let _ = lekton_rdf::triple!(&mut document; _:s <"http://e/p"> _:o <"http://e/g">);
}
