use std::io;

fn main() {
    println!("Hello worlds");
    println!("Enter a name:");
    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("failed to readline");

    print!("You entered {}", guess);

    iceramgay();
}

fn iceramgay() {
    let mut i = 0;
    loop {
        if i > 1000
        {
            println!("ICERAMGAYLLAST");
            break;
        }
        println!("ICERAMGAY");
        i += 1;
    }

}