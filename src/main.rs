use std::{error::Error, process};

use image::{ImageBuffer, Rgb};
use imageproc::{
    drawing::{draw_cubic_bezier_curve_mut, draw_filled_rect_mut},
    rect::Rect,
};

const WIDTH: i32 = 1080;
const HEIGHT: i32 = 1080;
const SCALE: i32 = 14;
const BG_COLOR: Rgb<u8> = Rgb([255, 255, 255]);

const COUNT: usize = 13;

enum Flip {
    RIGHT,
    UP,
    LEFT,
    DOWN,
}

fn main() {
    draw_fibonacci().unwrap_or_else(|err| {
        eprintln!("Application error: {err}");
        process::exit(1);
    })
}

fn draw_fibonacci() -> Result<(), Box<dyn Error>> {
    let fibonacci = fibonacci();
    print_fibonacci(&fibonacci);

    let mut image = ImageBuffer::from_pixel(WIDTH as u32, HEIGHT as u32, BG_COLOR);
    let colors = get_colors();

    let mut curr_flip = Flip::RIGHT;
    let mut curr_x = WIDTH / 2 - SCALE;
    let mut curr_y = HEIGHT / 2 - SCALE;
    let mut min_x = curr_x;
    let mut min_y = curr_y;

    let mut start_p = point(curr_x, curr_y);
    let mut ctr_a = point(curr_x, curr_y);
    let mut ctr_b = point(curr_x, curr_y + SCALE);
    let mut end_p = point(curr_x + SCALE, curr_y + SCALE);

    for (i, size) in fibonacci.iter().enumerate() {
        if i < fibonacci.len() - 1 {
            let size = size * SCALE;
            let next_size = fibonacci[i + 1] * SCALE;

            let color = colors[i % colors.len()];
            draw_rect(&mut image, curr_x, curr_y, size, color);
            let color = colors[(i + 3) % colors.len()];
            draw_cubic_bezier_curve_mut(&mut image, start_p, end_p, ctr_a, ctr_b, color);

            match curr_flip {
                Flip::RIGHT => {
                    curr_x += size;
                    curr_y = min_y;

                    start_p = point(curr_x, curr_y + next_size);
                    end_p = point(curr_x + next_size, curr_y);
                    ctr_a = point(curr_x, curr_y + next_size);
                    ctr_b = point(curr_x + next_size, curr_y + next_size);
                    curr_flip = Flip::UP;
                }
                Flip::UP => {
                    curr_y -= next_size;
                    min_y = curr_y;
                    curr_x = min_x;

                    start_p = point(curr_x + next_size, curr_y + next_size);
                    end_p = point(curr_x, curr_y);
                    ctr_a = point(curr_x + next_size, curr_y + next_size);
                    ctr_b = point(curr_x + next_size, curr_y);
                    curr_flip = Flip::LEFT;
                }
                Flip::LEFT => {
                    curr_x -= next_size;
                    min_x = curr_x;

                    start_p = point(curr_x + next_size, curr_y);
                    end_p = point(curr_x, curr_y + next_size);
                    ctr_a = point(curr_x + next_size, curr_y);
                    ctr_b = point(curr_x, curr_y);
                    curr_flip = Flip::DOWN;
                }
                Flip::DOWN => {
                    curr_y += size;

                    start_p = point(curr_x, curr_y);
                    end_p = point(curr_x + next_size, curr_y + next_size);
                    ctr_a = point(curr_x, curr_y);
                    ctr_b = point(curr_x, curr_y + next_size);
                    curr_flip = Flip::RIGHT;
                }
            }
        }
    }

    image.save("fibonacci.png")?;
    println!("\nfibonacci.png created!");
    Ok(())
}

fn draw_rect(image: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, x: i32, y: i32, size: i32, color: Rgb<u8>) {
    let rect = Rect::at(x, y).of_size(size as u32, size as u32);
    draw_filled_rect_mut(image, rect, color);
}

fn fibonacci() -> Vec<i32> {
    let mut nums: Vec<i32> = vec![1, 1];
    for i in 2..=COUNT {
        nums.push(nums[i - 2] + nums[i - 1]);
    }
    nums
}

fn print_fibonacci(numbers: &Vec<i32>) {
    println!("sequence of fibonacci ({}): ", COUNT);
    for (i, val) in numbers.iter().enumerate() {
        println!("|{}\t{val}", i + 1);
    }
}

fn point(x: i32, y: i32) -> (f32, f32) {
    (x as f32, y as f32)
}

fn get_colors() -> Vec<Rgb<u8>> {
    vec![
        Rgb([96, 108, 56]),
        Rgb([40, 54, 24]),
        Rgb([254, 250, 224]),
        Rgb([221, 161, 94]),
        Rgb([188, 108, 37]),
    ]
    // vec![
    //     Rgb([61, 52, 139]),
    //     Rgb([118, 120, 237]),
    //     Rgb([247, 184, 1]),
    //     Rgb([241, 135, 1]),
    //     Rgb([243, 91, 4]),
    // ]
}
