fn main() {
    let mut document = lekton_rdf::Document::new();
    let _ = lekton_rdf::quad!(&mut document; _:s <"http://e/p"> _:o "g");
}
