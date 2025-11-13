
use minifb::{Key, Window, WindowOptions};
use rayon::prelude::*;

#[derive(Clone, Copy, Debug)]
struct Complex {
    re: f32,
    im: f32,
}

impl Complex {
    #[inline(always)]
    fn new(re: f32, im: f32) -> Complex {
        Complex { re, im }
    }

    #[inline(always)]
    fn square(self) -> Complex {
        Complex {
            re: (self.re * self.re) - (self.im * self.im),
            im: 2.0 * self.re * self.im,
        }
    }

    #[inline(always)]
    fn square_mag(self) -> f32 {
        self.re * self.re + self.im * self.im
    }

    #[inline(always)]
    fn add(self, other: Complex) -> Complex {
        Complex {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }
}

fn mandelbrot(c: Complex, max_iters: u32) -> u32 {
    let mut z = Complex::new(0.0, 0.0);
    let mut iter = 0;

    while z.square_mag() <= 4.0 && iter < max_iters {
        z = z.square().add(c);
        iter += 1;
    }

    iter
}

fn colorize(iter: u32, max_iters: u32) -> u32 {
    if iter == max_iters {
        0x000000
    } else {
        let t =  iter as f32 / max_iters as f32;
        let r = (9. * (1. - t) * t * t * t * 255.) as u32;
        let g = (15. * (1. - t) * (1. - t) * t * t * 255.) as u32;
        let b = (8.5 * (1. - t) * (1. - t) * (1. - t) * t * 255.) as u32;
        (r << 16) | (g << 8) | b
    }
}

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut window = Window::new(
        "Mandelbrot Fraktal",
        WIDTH,
        HEIGHT,
        WindowOptions::default()
    )?;

    let max_iters = 1000;
    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut redraw = true;

    let mut center = Complex::new(-0.5, 0.);
    let mut scale = 3.;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let aspect_ratio = HEIGHT as f32 / WIDTH as f32;

        let half_b = scale / 2.;
        let half_h = scale * aspect_ratio / 2.;

        let x_min = center.re - half_b;
        let x_max = center.re + half_b;
        let y_min = center.im - half_h;
        let y_max = center.im + half_h;

        if redraw {
            let x_coords = (0..WIDTH)
                .map(|x| x_min + (x as f32 / WIDTH as f32) * (x_max - x_min))
                .collect::<Vec<f32>>();

            let y_coords = (0..HEIGHT)
                .map(|y| y_min + (y as f32 / HEIGHT as f32) * (y_max - y_min))
                .collect::<Vec<f32>>();

            let colors = (0..=max_iters)
                .map(|i| colorize(i, max_iters))
                .collect::<Vec<u32>>();

            buffer
                .par_chunks_mut(WIDTH)
                .enumerate()
                .for_each(|(y, row)| {
                    let im = y_coords[y];
                    for (x, pixel) in row.iter_mut().enumerate() {
                        let c = Complex::new(x_coords[x], im);
                        let iter = mandelbrot(c, max_iters);
                        *pixel = colors[iter as usize];
                    }
                }
            );

            redraw = false;
        }
        
        window.update_with_buffer(&buffer, WIDTH, HEIGHT)?;    
        let step = scale * 0.05;
        
        if window.is_key_down(Key::W) {
            redraw = true;
            center.im -= step;
        }
        if window.is_key_down(Key::S) {
            redraw = true;
            center.im += step;
        }
        if window.is_key_down(Key::A) {
            redraw = true;
            center.re -= step;
        }
        if window.is_key_down(Key::D) {
            redraw = true;
            center.re += step;
        }

        if window.is_key_down(Key::Q) {
            redraw = true;
            scale *= 1.1;
        }
        if window.is_key_down(Key::E) {
            redraw = true;
            scale *= 0.9;
        }
    }

    Ok(())
}