# Practice: Modules that use each other

Write an inventory module with a nested item module, where code refers to its parent with super.

Specification:
- pub mod inventory contains pub const TAX_RATE: f64 = 0.15 and pub mod item.
- item has pub struct Item { pub name: String, pub price: f64, pub qty: u32 } and a method price_with_tax(&self) that uses super::TAX_RATE.
- inventory has pub fn total_value(items: &[item::Item]) -> f64: the sum of price_with_tax * qty for all items.

Examples:
- an Item with price 10.0 has price_with_tax 11.5
- total_value of [10.0 x 2, 4.0 x 1] is 27.6

Edge cases: an empty slice has total 0.0.

## Hints

- super:: refers to the parent module, like .. in a file path.
- Inside inventory, the nested module is reached as item::Item.
- Loop over items and add price_with_tax() * f64::from(qty) to a total that starts at 0.0.

## Explanation

super keeps a child module tied to its parent without spelling out the whole path from the crate root, so moving the pair elsewhere doesn't break it. The same structure works when the modules move into inventory.rs and inventory/item.rs.
