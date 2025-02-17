use super::noise::PerlinNoise;

pub fn test_perlin_noise() {
    // Create a new Perlin noise generator with grid size 256
    let noise = PerlinNoise::new(256);

    //3.0 - 6.0
    match noise.generate_image(512, 512, 3.0, "perlin_noise.png") {
        Ok(_) => println!("Successfully generated perlin_noise.png"),
        Err(e) => eprintln!("Error generating image: {}", e),
    }
}
