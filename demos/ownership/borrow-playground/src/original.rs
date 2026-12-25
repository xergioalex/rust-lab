fn main() {
    let mut playlist = vec!["Despacito", "Bohemian Rhapsody"];
    let first = &playlist[0];
    println!("Now playing: {first}");
    playlist.push("La camisa negra");
    println!("{} songs", playlist.len());
}
