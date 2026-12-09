macro_rules! skip_duplicates {
    ($curr:expr) => {
        while let Some(next_node) = $curr.next.as_mut() {
            if $curr.val == next_node.val {
                $curr.next = next_node.next.take();
            } else {
                break;
            }
        }
    };
}

impl Solution {
    pub fn delete_duplicates(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut current = head.as_mut();

        while let Some(node) = current {
            skip_duplicates!(node);
            current = node.next.as_mut();
        }

        head
    }
}