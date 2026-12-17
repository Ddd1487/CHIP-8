use minifb::{Window, WindowOptions};

const WINDOW_WIDTH: usize = 64;
const WINDOW_HEIGHT: usize = 32;
const TARGET_FPS: usize = 60;
fn initialize_window() -> Result<(), Box<dyn std::error::Error>> {
    //let mut buffer: Vec<usize> = vec![window_height * window_width];
    let mut window = Window::new( "test_window", WINDOW_WIDTH, WINDOW_HEIGHT, WindowOptions::default())?;
    window.set_target_fps(TARGET_FPS);
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");
    initialize_window()?;
    Ok(())
}
