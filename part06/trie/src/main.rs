use trie::Trie;

fn main() {
    let mut trie = Trie::new();

    let words = ["rust", "rustacean", "rusty", "ruby", "run", "react", "cat"];
    for word in words.iter() {
        trie.insert(*word);
    }

    println!("search('rust'): {}", trie.search("rust"));
    println!("search('rus'):  {}", trie.search("rus"));
    println!("starts_with('rus'): {}", trie.starts_with("rus"));

    println!("\n'ru'로 시작하는 단어:");
    for word in trie.autocomplete("ru") {
        println!("\t{}", word);
    }

    println!("\n'rust'로 시작하는 단어:");
    for word in trie.autocomplete("rust") {
        println!("\t{}", word);
    }
}
