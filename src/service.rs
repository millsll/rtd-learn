#[allow(unused)]
use crate::storage::{self, add_item as storage_add_item, update_item};

pub fn add_item() {
    storage_add_item()
}

pub fn list_uncompleted() {
    println!("list uncompleted");
}

pub fn complete_item() {
    println!("complete item");
}

pub fn list_completed() {
    println!("list completed");
}

pub fn uncomplete_item() {
    println!("uncomplete item");
}

pub fn delete_item() {
    println!("delete item");
}

pub fn list_deleted() {
    println!("list deleted");
}

pub fn restore_item() {
    println!("restore item");
}

pub fn destroy_deleted() {
    println!("destroy deleted");
}

pub fn list_all() {
    println!("list all");
}

pub fn clear() {
    println!("clear");
}
