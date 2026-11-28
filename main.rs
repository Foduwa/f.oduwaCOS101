use std::io;

fn main() {
    println!("Shape Calculator");
    println!("1. Area of Trapezium");
    println!("2. Area of Rhombus");
    println!("3. Area of Parallelogram");
    println!("4. Surface Area of Cube");
    println!("5. Volume of Cylinder");
    println!("Enter your choice:");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read input");
    let choice: i32 = choice.trim().parse().expect("Invalid input");

    if choice == 1 {
        let ans = trapezium();
        println!("Area of trapezium = {}", ans);
    } else if choice == 2 {
        let ans = rhombus();
        println!("Area of rhombus = {}", ans);
    } else if choice == 3 {
        let ans = parallelogram();
        println!("Area of parallelogram = {}", ans);
    } else if choice == 4 {
        let ans = cube();
        println!("Surface area of cube = {}", ans);
    } else if choice == 5 {
        let ans = cylinder();
        println!("Volume of cylinder = {}", ans);
    } else {
        println!("Invalid choice");
    }
}

fn trapezium() -> f64 {
    let mut h = String::new();
    let mut b1 = String::new();
    let mut b2 = String::new();

    println!("Enter height:");
    io::stdin().read_line(&mut h).expect("Failed to read input");
    let height: f64 = h.trim().parse().expect("Invalid number");

    println!("Enter base 1:");
    io::stdin().read_line(&mut b1).expect("Failed to read input");
    let base1: f64 = b1.trim().parse().expect("Invalid number");

    println!("Enter base 2:");
    io::stdin().read_line(&mut b2).expect("Failed to read input");
    let base2: f64 = b2.trim().parse().expect("Invalid number");

    let area = height / 2.0 * (base1 + base2);
    return area;
}

fn rhombus() -> f64 {
    let mut d1 = String::new();
    let mut d2 = String::new();

    println!("Enter diagonal 1:");
    io::stdin().read_line(&mut d1).expect("Failed to read input");
    let diagonal1: f64 = d1.trim().parse().expect("Invalid number");

    println!("Enter diagonal 2:");
    io::stdin().read_line(&mut d2).expect("Failed to read input");
    let diagonal2: f64 = d2.trim().parse().expect("Invalid number");

    let area = 0.5 * diagonal1 * diagonal2;
    return area;
}

fn parallelogram() -> f64 {
    let mut b = String::new();
    let mut a = String::new();

    println!("Enter base:");
    io::stdin().read_line(&mut b).expect("Failed to read input");
    let base: f64 = b.trim().parse().expect("Invalid number");

    println!("Enter altitude:");
    io::stdin().read_line(&mut a).expect("Failed to read input");
    let altitude: f64 = a.trim().parse().expect("Invalid number");

    let area = base * altitude;
    return area;
}

fn cube() -> f64 {
    let mut s = String::new();

    println!("Enter side:");
    io::stdin().read_line(&mut s).expect("Failed to read input");
    let side: f64 = s.trim().parse().expect("Invalid number");

    let area = 6.0 * side * side;
    return area;
}

fn cylinder() -> f64 {
    let mut r = String::new();
    let mut h = String::new();
    let pi = 22.0 / 7.0;

    println!("Enter radius:");
    io::stdin().read_line(&mut r).expect("Failed to read input");
    let radius: f64 = r.trim().parse().expect("Invalid number");

    println!("Enter height:");
    io::stdin().read_line(&mut h).expect("Failed to read input");
    let height: f64 = h.trim().parse().expect("Invalid number");

    let volume = pi * radius * radius * height;
    return volume;
}


