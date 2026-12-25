fn play(songs: Vec<&str>) {
    println!("Playing {} songs", songs.len());
}

fn main() {
    let playlist = vec!["Despacito", "Bohemian Rhapsody"];
    play(playlist);
    println!("{} songs left", playlist.len());
}
