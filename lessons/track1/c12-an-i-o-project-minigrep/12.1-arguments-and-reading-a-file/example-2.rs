fn main() {
    let args: Vec<String> = vec!["minigrep".into(), "body".into()];        // the user forgot the file
    println!("got {} arguments: {:?}", args.len(), args);
    let file_path = &args[2];
    println!("never reached: {file_path}");
}