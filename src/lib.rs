use std::mem;
pub struct Node<T : Default + std::fmt::Display> {
    value: T,
    next: Option<Box<Node<T>>>,
}

pub struct LinkedList<T : Default + std::fmt::Display> {
    head: Option<Box<Node<T>>>,
}

impl<T : Default + std::fmt::Display> LinkedList<T> {
   pub fn new() -> Self {
        LinkedList { head : None}
    }

    pub fn prepend(&mut self, value: T) {
        let new_node = Node { value: value, next: mem::replace(&mut self.head, None) };
        let boxed_node = Some(Box::new(new_node));
               
       self.head = boxed_node;
    }

    pub fn print(&self) {
        if self.head.is_none() {
            print!("Linked list is empty.")
        }
        else {

            let mut current = &self.head;  
            while let Some(node) = current {
                println!("Value: {}", node.value);

                current = &node.next;
            }
        }
    }

    pub fn pop(&mut self) -> Option<T>{
    
        match self.head.take() {
            Some(node) => { self.head= node.next; Some(node.value)},
            None => None
        }
    }

    pub fn from_vec(&mut self, vector: Vec<T>){
        for item in vector {
            self.prepend(item);
        }
    }
}

fn main() {
    let mut linked_list = LinkedList::<i32>::new();

    let vector: Vec<i32> = (0..10000).collect();

    linked_list.from_vec(vector);
    linked_list.print();

     let popped_value = match linked_list.pop()
     {Some(node) => node.to_string(), None => "Nothing".to_string() };

    println!("Popped value: {}", popped_value);

    linked_list.print();
}