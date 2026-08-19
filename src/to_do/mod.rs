pub mod structs;

use structs::done::Done;
use structs::pending::Pending;
pub enum ItemTypes {
    Pending(Pending),
    Done(Done),
}
pub fn to_do_factory(item_type: &str, item_title: &str) -> Result<ItemTypes, &'static str> {
    if item_type == "pending" {
        let pending_item = Pending::new(item_title);
        Ok(ItemTypes::Pending(pending_item))
    } else if item_type == "done" {
        let done_item = Done::new(item_title);
        Ok(ItemTypes::Done(done_item))
    } else {
        Err("this is not accepted")
    }
}

/// Builds a to-do item from a status string and a title.
pub fn build_item_from_kind(kind: &str, title: &str) -> Result<ItemTypes, &'static str> {
    match kind {
        "pending" => Ok(ItemTypes::Pending(Pending::new(title))),
        "done" => Ok(ItemTypes::Done(Done::new(title))),
        _ => Err("this is not accepted"),
    }
}
