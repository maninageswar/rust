#[derive(Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

fn main() {
    let node3: ListNode = ListNode {
        val:1,
        next: None,
    };

    let node2: ListNode = ListNode {
        val:1,
        next: Some(Box::new(node3)),
    };

    let node1: ListNode = ListNode {
        val:0,
        next: Some(Box::new(node2)),
    };

    println!("{:?}", node1.next);
}