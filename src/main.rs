use rand::Rng;
use rppal::gpio::{Gpio, OutputPin, Result};
use std::thread::sleep;
use std::time::Duration;

// Define your non-standard BCM GPIO pin numbers
const CS_PIN: u8 = 8; // Example: BCM GPIO 8
const SCLK_PIN: u8 = 25; // Example: BCM GPIO 23 (your non-standard SCLK)
const MOSI_PIN: u8 = 12; // Example: BCM GPIO 24 (your non-standard MOSI)
// You would also need a MISO pin (InputPin) for reading data.

struct SoftwareSpi {
    cs: OutputPin,
    sclk: OutputPin,
    mosi: OutputPin,
    // miso: InputPin, // Include this if you need to read data
    delay: Duration,
}

impl SoftwareSpi {
    pub fn new() -> Result<Self> {
        let gpio = Gpio::new()?;

        let mut cs = gpio.get(CS_PIN)?.into_output();
        let mut sclk = gpio.get(SCLK_PIN)?.into_output();
        let mut mosi = gpio.get(MOSI_PIN)?.into_output();
        // let miso = gpio.get(MISO_PIN)?.into_input();

        // Initialize pins to a safe, idle state (e.g., SCLK low, CS high)
        sclk.set_low();
        cs.set_high(); // CS is active-low
        mosi.set_low();

        Ok(SoftwareSpi {
            cs,
            sclk,
            mosi,
            // miso,
            // A small delay to define the clock speed. Adjust this!
            delay: Duration::from_nanos(5),
        })
    }

    pub fn write_byte(&mut self, data: u8) -> Result<()> {
        // Assume CS has already been set low by the calling function

        for i in (0..8).rev() {
            // Iterate from MSB (bit 7) down to LSB (bit 0)

            // 1. Set MOSI line based on the current bit
            if (data >> i) & 0x01 == 1 {
                self.mosi.set_high();
            } else {
                self.mosi.set_low();
            }
            sleep(self.delay);

            // 2. Pulse SCLK (low -> high -> low)
            self.sclk.set_high();
            sleep(self.delay);

            // (Optional: Read MISO here if you were doing full-duplex)

            self.sclk.set_low();
            sleep(self.delay);
        }

        Ok(())
    }

    pub fn transfer(&mut self, data: &[u8]) -> Result<()> {
        // Start transmission: Set CS low (assuming active low)
        self.cs.set_low();
        sleep(self.delay); // Small wait after setting CS

        for &byte in data {
            self.write_byte(byte)?;
        }

        // End transmission: Set CS high
        self.cs.set_high();

        Ok(())
    }
}

struct XmasTree {
    spi: SoftwareSpi,
    pixels: [Pixel; 25],
}

#[derive(Clone, Copy, Debug)]
struct Pixel {
    brightness: u8,
    red: u8,
    green: u8,
    blue: u8,
}

impl XmasTree {
    pub fn new() -> Result<Self> {
        let spi = match SoftwareSpi::new() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Error initializing SPI: {}", e);
                return Err(e);
            }
        };
        let init = Pixel {
            brightness: 100,
            red: 0,
            green: 0,
            blue: 0,
        };

        Ok(XmasTree {
            spi,
            pixels: [init; 25],
        })
    }

    pub fn red(&mut self) -> Result<()> {
        println!("Red...");
        for pixel in self.pixels.iter_mut() {
            pixel.red = 255;
            pixel.green = 0;
            pixel.blue = 0;
        }
        self.update()?;
        Ok(())
    }
    pub fn green(&mut self) -> Result<()> {
        println!("Green...");
        for pixel in self.pixels.iter_mut() {
            pixel.red = 0;
            pixel.green = 255;
            pixel.blue = 0;
        }
        self.update()?;
        Ok(())
    }
    pub fn blue(&mut self) -> Result<()> {
        println!("Blue...");
        for pixel in self.pixels.iter_mut() {
            pixel.red = 0;
            pixel.green = 0;
            pixel.blue = 255;
        }
        self.update()?;
        Ok(())
    }

    pub fn star(&mut self) -> Result<()> {
        println!("Star...");
        for i in 0..self.pixels.len() {
            self.pixels[i].red = 0;
            self.pixels[i].green = 0;
            self.pixels[i].blue = 0;
        }
        self.pixels[3].red = 255;
        self.pixels[3].green = 255;
        self.pixels[3].blue = 255;

        let mut rng = rand::rng();
        for _ in 0..10 {
            self.pixels[3].brightness = rng.random_range(239..=255);
            self.update()?;
        }
        Ok(())
    }

    pub fn sparkle(&mut self, count: usize) -> Result<()> {
        println!("sparkle...");

        let mut rng = rand::rng();

        for _ in 0..count {
            for j in 0..self.pixels.len() {
                self.pixels[j].red = rng.random_range(0..=255);
                self.pixels[j].green = rng.random_range(0..=255);
                self.pixels[j].blue = rng.random_range(0..=255);
            }
            self.update()?;
        }
        Ok(())
    }

    pub fn off(&mut self) -> Result<()> {
        println!("Off...");
        for pixel in self.pixels.iter_mut() {
            pixel.red = 0;
            pixel.green = 0;
            pixel.blue = 0;
        }
        self.update()?;
        Ok(())
    }

    pub fn update(&mut self) -> Result<()> {
        let start: [u8; 4] = [0, 0, 0, 0];
        let end: [u8; 5] = [0, 0, 0, 0, 0];

        let mut pixel_buffer: [u8; 100] = [0; 100];
        let mut index = 0;
        for pixel in self.pixels.iter() {
            pixel_buffer[index] = pixel.brightness;
            pixel_buffer[index + 1] = pixel.blue;
            pixel_buffer[index + 2] = pixel.green;
            pixel_buffer[index + 3] = pixel.red;
            index += 4;
        }

        let mut temp: Vec<u8> = Vec::with_capacity(109);
        temp.extend_from_slice(&start);
        temp.extend_from_slice(&pixel_buffer);
        temp.extend_from_slice(&end);

        let data: [u8; 109] = temp.try_into().unwrap();

        self.spi.transfer(&data)?;
        Ok(())
    }
}

fn main() -> Result<()> {
    println!("Initializing XmasTree...");

    let mut tree = match XmasTree::new() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error init tree: {}", e);
            return Err(e);
        }
    };
    tree.star()?;
    sleep(Duration::from_millis(500));
    tree.sparkle(20)?;
    sleep(Duration::from_millis(500));
    tree.red()?;
    sleep(Duration::from_millis(500));
    tree.green()?;
    sleep(Duration::from_millis(500));
    tree.blue()?;
    sleep(Duration::from_millis(500));
    tree.off()?;

    Ok(())
}
