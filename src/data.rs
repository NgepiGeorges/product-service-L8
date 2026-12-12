// AI DISCLOSURE: This file was adapted from the course starter code (product-service-L8)
// with help from Claude (Anthropic, 2026), a generative AI assistant. Reviewed by
// Georges Ndongmo Ngepi for the CST8915 Final Project (Best Buy prototype).
//
// What changed: the pet-store toys were replaced by a Best Buy electronics catalog.
// IDs and prices must stay the same as in virtual-customer (src/main.rs) and in
// analytics-exporter (catalog.json), so the analytics results are correct.

use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Ultrabook 14\" Laptop".to_string(),
            price: 1199.99,
            description: "A thin and light 14-inch laptop for school and work. 16 GB of memory, a fast 512 GB SSD and all-day battery life.".to_string(),
            image: "/images/laptop.svg".to_string()
        },
        Product {
            id: 2,
            name: "Gaming Laptop 16\"".to_string(),
            price: 1899.99,
            description: "A 16-inch gaming laptop with a dedicated graphics card, 32 GB of memory and a 165 Hz screen for smooth games.".to_string(),
            image: "/images/gaming-laptop.svg".to_string()
        },
        Product {
            id: 3,
            name: "55\" 4K UHD Smart TV".to_string(),
            price: 699.99,
            description: "A 55-inch 4K smart TV with HDR, built-in streaming apps and three HDMI ports.".to_string(),
            image: "/images/tv.svg".to_string()
        },
        Product {
            id: 4,
            name: "65\" OLED 4K TV".to_string(),
            price: 1999.99,
            description: "A 65-inch OLED TV with perfect blacks, Dolby Vision and a 120 Hz panel for movies and sports.".to_string(),
            image: "/images/oled-tv.svg".to_string()
        },
        Product {
            id: 5,
            name: "Wireless Noise-Cancelling Headphones".to_string(),
            price: 349.99,
            description: "Over-ear Bluetooth headphones with active noise cancelling and up to 30 hours of battery.".to_string(),
            image: "/images/headphones.svg".to_string()
        },
        Product {
            id: 6,
            name: "True Wireless Earbuds".to_string(),
            price: 179.99,
            description: "Small Bluetooth earbuds with a charging case, touch controls and water resistance.".to_string(),
            image: "/images/earbuds.svg".to_string()
        },
        Product {
            id: 7,
            name: "Smartphone 128 GB".to_string(),
            price: 999.99,
            description: "An unlocked 5G smartphone with a 6.1-inch display, 128 GB of storage and a triple camera.".to_string(),
            image: "/images/smartphone.svg".to_string()
        },
        Product {
            id: 8,
            name: "10.9\" Tablet 64 GB".to_string(),
            price: 449.99,
            description: "A 10.9-inch tablet for reading, video calls and drawing. Wi-Fi, 64 GB of storage.".to_string(),
            image: "/images/tablet.svg".to_string()
        },
        Product {
            id: 9,
            name: "Game Console 1 TB".to_string(),
            price: 649.99,
            description: "A home game console with 1 TB of storage, 4K gaming and one wireless controller.".to_string(),
            image: "/images/console.svg".to_string()
        },
        Product {
            id: 10,
            name: "Smartwatch GPS 44 mm".to_string(),
            price: 399.99,
            description: "A GPS smartwatch with heart-rate tracking, sleep tracking and notifications from your phone.".to_string(),
            image: "/images/smartwatch.svg".to_string()
        }
    ]
}

// Best Buy change: unit tests for the catalog (written with help from Claude, reviewed by Georges).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_ten_products_with_ids_1_to_10() {
        let products = fetch_products(&Settings::new());
        assert_eq!(products.len(), 10);
        let mut ids: Vec<i32> = products.iter().map(|p| p.id).collect();
        ids.sort();
        assert_eq!(ids, (1..=10).collect::<Vec<i32>>());
    }

    #[test]
    fn every_product_has_a_price_and_a_local_image() {
        for p in fetch_products(&Settings::new()) {
            assert!(p.price > 0.0, "product {} has no price", p.id);
            assert!(p.image.starts_with("/images/") && p.image.ends_with(".svg"));
            assert!(!p.name.is_empty() && !p.description.is_empty());
        }
    }
}
