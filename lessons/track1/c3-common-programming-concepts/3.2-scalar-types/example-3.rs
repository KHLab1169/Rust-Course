fn main() {
    let cents: u32 = 297;

    let dollars = cents / 100; // full dollars
    let left = cents % 100; // what is left: 97

    let quarters = left / 25; // full quarters in 97
    let left = left % 25; // shadowing: the new leftover, 22

    let dimes = left / 10;
    let pennies = left % 10;

    println!("{dollars} dollars, {quarters} quarters, {dimes} dimes, {pennies} cents");

    let total: u32 = 3661;
    println!("{} h {} min {} s", total / 3600, total % 3600 / 60, total % 60);
}