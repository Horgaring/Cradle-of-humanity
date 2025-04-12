use rand::Rng;
use image::{ImageBuffer, Rgb};

pub struct PerlinNoise {
    pub vectors: Vec<Vec<u16>>,
    pub octaves: u32,
    pub persistence: f32,
    pub lacunarity: f32,
}

impl PerlinNoise {
    #[allow(clippy::needless_range_loop)]
    pub fn new(size: usize) -> Self {
        let mut rng = rand::rng();
        let mut vectors: Vec<Vec<u16>> = vec![vec![0; size]; size];
        for x in 0..size {
            for y in 0..size {
                vectors[x][y] = rng.random_range(0..360);
            }
        }
        Self { 
            vectors,
            octaves: 4,
            persistence: 0.5,
            lacunarity: 2.0,
        }
    }

    #[allow(clippy::needless_range_loop)]
    pub fn with_octaves(size: usize, octaves: u32, persistence: f32, lacunarity: f32) -> Self {
        let mut rng = rand::rng();
        let mut vectors: Vec<Vec<u16>> = vec![vec![0; size]; size];
        for x in 0..size {
            for y in 0..size {
                vectors[x][y] = rng.random_range(0..360);
            }
        }
        Self { 
            vectors,
            octaves,
            persistence,
            lacunarity,
        }
    }

    pub fn get_value(&self, x: f32, y: f32) -> f32 {
        // find grid cell coordinates
        let ix = x.floor();
        let iy = y.floor();
        
        // get relative coordinates within the cell
        let fx = x - ix;
        let fy = y - iy;
        
        // compute dot products
        let leftdowndotx = (0.0 - fx) * (self.vectors[ix as usize][iy as usize] as f32).cos();
        let leftdowndoty = (0.0 - fy) * (self.vectors[ix as usize][iy as usize] as f32).sin();
        let leftdowndot = leftdowndotx + leftdowndoty;

        let rightdowndotx = (1.0 - fx) * (self.vectors[(ix + 1.0) as usize][iy as usize] as f32).cos();
        let rightdowndoty = (0.0 - fy) * (self.vectors[(ix + 1.0) as usize][iy as usize] as f32).sin();
        let rightdowndot = rightdowndotx + rightdowndoty;

        let leftupdotx = (0.0 - fx) * (self.vectors[ix as usize][(iy + 1.0) as usize] as f32).cos();
        let leftupdoty = (1.0 - fy) * (self.vectors[ix as usize][(iy + 1.0) as usize] as f32).sin();
        let leftupdot = leftupdotx + leftupdoty;

        let rightupdotx = (1.0 - fx) * (self.vectors[(ix + 1.0) as usize][(iy + 1.0) as usize] as f32).cos();
        let rightupdoty = (1.0 - fy) * (self.vectors[(ix + 1.0) as usize][(iy + 1.0) as usize] as f32).sin();
        let rightupdot = rightupdotx + rightupdoty;

        // fade functions for smooth interpolation
        let u = Self::fade(fx);
        let v = Self::fade(fy);

        // interpolate between the values
        let x1 = Self::lerp(u, leftdowndot, rightdowndot);
        let x2 = Self::lerp(u, leftupdot, rightupdot);
        let value = Self::lerp(v, x1, x2);

        // normalize to [0, 1] range
        (value + 1.0) * 0.5
    }

    fn fade(t: f32) -> f32 {
        // Improved fade function (6t^5 - 15t^4 + 10t^3)
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    fn lerp(t: f32, a: f32, b: f32) -> f32 {
        a + t * (b - a)
    }


    pub(super) fn generate_image(&self, width: u32, height: u32, scale: f32, filename: &str) -> Result<(), image::ImageError> {
        let mut img = ImageBuffer::new(width, height);

        for x in 0..width {
            for y in 0..height {
                let nx = x as f32 * scale / width as f32;
                let ny = y as f32 * scale / height as f32;

                let mut total = 0.0;
                let mut frequency = 1.0;
                let mut amplitude = 1.0;
                let mut max_value = 0.0;

                for _ in 0..self.octaves {
                    total += self.get_value(nx * frequency, ny * frequency) * amplitude;
                    max_value += amplitude;
                    amplitude *= self.persistence;
                    frequency *= self.lacunarity;
                }

                // Normalize the result
                total /= max_value;

                let color_val = (total * 255.0) as u8;
                img.put_pixel(x, y, Rgb([color_val, color_val, color_val]));
            }
        }

        img.save(filename)?;
        Ok(())
    }
}
