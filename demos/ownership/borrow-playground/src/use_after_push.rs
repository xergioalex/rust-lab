fn main() {
    let mut playlist = vec!["Despacito", "Bohemian Rhapsody"];
    let first = &playlist[0];
    playlist.push("La camisa negra");
    println!("Now playing: {first}");
    println!("{} songs", playlist.len());
}
