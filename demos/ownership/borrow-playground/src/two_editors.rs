fn main() {
    let mut playlist = vec!["Despacito", "Bohemian Rhapsody"];
    let ana = &mut playlist;
    let luis = &mut playlist;
    ana.push("La camisa negra");
    luis.clear();
}
