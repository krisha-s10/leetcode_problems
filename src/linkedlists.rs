// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>,
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }

    fn push1(mut list: ListNode, val:i32) -> Self{
        let mut current = &mut list;

        while let Some(ref mut x) = current.next{
            current = x;
        }

        current.next= Some(Box::new(ListNode::new(val)));

        list
    }

    fn size(list: ListNode) -> i32{
        let mut count = 0;
        let mut current = Some(list);
        while let Some(x) = current {
            count +=1;
            current = x.next.as_deref().cloned();
        }
        count
    }

    fn delete(mut list: ListNode) -> Self{
        let mut current = &mut list;
        while current.next.is_some(){
            current = current.next.as_mut().unwrap();
        }
        current.next=None;

        list
    }
    fn retrieve_at_index(mut list: &ListNode, index:usize) -> Option<&ListNode> {
        let mut current = list;
        for i in 0..index{
            current = current.next.as_deref()?;
        }
        Some(current)
    }

    fn insert_at_index(mut list: ListNode, index:usize, val:i32) -> Self {
        let mut current = &mut list;
        for i in 0..index-1{
            match current.next.as_mut() {
                Some(node) => current = node,
                None=>return list,

            }
        }
        let mut n2 = Box::new(ListNode::new(val));
        n2.next=current.next.take();
        current.next= Option::from(n2);
        list
    }
}


#[cfg(test)]
mod tests {
    use crate::linkedlists::ListNode;

    #[test]

    fn create_list_node(){
        let list = ListNode::new(1);
        let list2 = ListNode::push1(list,2);
        let list3 = ListNode::push1(list2,3);
        let list4 = ListNode::push1(list3,4);
        let list5 = ListNode::push1(list4,5);
        let list6 = ListNode::insert_at_index(list5, 2,10);
        let x = ListNode::retrieve_at_index(&list6, 2);

        println!("{:?}",x);
        println!("{:?}",list6);

    }
}