use slabigator::{Error, Slab};
use std::convert::Infallible;

#[cfg(all(
    target_pointer_width = "64",
    not(feature = "slot_u64"),
    not(feature = "slot_usize")
))]
#[test]
fn test_rejects_capacity_larger_than_slot_range() {
    let capacity = u32::MAX as usize + 1;
    assert!(matches!(
        Slab::<()>::with_capacity(capacity),
        Err(Error::TooLarge)
    ));
}

#[test]
fn test_capacity_with_zero_sized_storage() {
    let mut slab = Slab::<Infallible>::with_capacity(3).unwrap();

    assert_eq!(slab.capacity(), 3);
    assert_eq!(slab.free(), 3);
    assert_eq!(slab.get(3), Err(Error::InvalidSlot));

    slab.clear();
    assert_eq!(slab.capacity(), 3);
}

#[test]
fn test_zero_capacity() {
    let mut slab = Slab::<i32>::with_capacity(0).unwrap();

    assert_eq!(slab.capacity(), 0);
    assert_eq!(slab.len(), 0);
    assert_eq!(slab.free(), 0);
    assert!(slab.is_empty());
    assert!(slab.is_full());
    assert_eq!(slab.push_front(1), Err(Error::Full));
    assert_eq!(slab.pop_back(), None);
    assert_eq!(slab.get(0), Err(Error::InvalidSlot));
    assert_eq!(slab.remove(0), Err(Error::InvalidSlot));

    slab.clear();
    assert!(slab.is_empty());
    assert!(slab.is_full());
}

#[test]
fn test_from_iterator_without_size_hint() {
    let mut values = 1..=3;
    let iter = std::iter::from_fn(move || values.next());
    let slab: Slab<_> = iter.collect();

    assert_eq!(slab.capacity(), 3);
    assert_eq!(slab.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);

    let empty: Slab<i32> = std::iter::empty().collect();
    assert_eq!(empty.capacity(), 0);
    assert!(empty.is_empty());
}

#[test]
fn test_collection_traits_accept_non_clone_elements() {
    #[derive(Debug, PartialEq)]
    struct NonClone(i32);

    let collected: Slab<_> = [NonClone(1), NonClone(2)].into_iter().collect();
    let collected_values: Vec<_> = collected.iter().map(|value| value.0).collect();
    assert_eq!(collected_values, vec![1, 2]);

    let mut slab = Slab::with_capacity(2).unwrap();
    slab.extend([NonClone(1), NonClone(2)]);
    let values: Vec<_> = slab.iter().map(|value| value.0).collect();
    assert_eq!(values, vec![2, 1]);
}

#[test]
fn test_from_iterator() {
    // Create a vector of values
    let input = vec![1, 2, 3, 4, 5];

    // Collect into a slab
    let slab: Slab<_> = input.into_iter().collect();

    // Verify the size
    assert_eq!(slab.len(), 5);

    // In the current implementation, elements maintain their original order
    let expected = vec![1, 2, 3, 4, 5];

    // Verify elements have the expected order
    let output: Vec<_> = slab.iter().copied().collect();
    assert_eq!(output, expected);
}

#[test]
fn test_extend_functionality() {
    let mut slab = Slab::with_capacity(5).unwrap();
    slab.push_front(1).unwrap();
    slab.push_front(2).unwrap();

    // Extend with more elements
    slab.extend(vec![3, 4, 5]);

    // Verify size
    assert_eq!(slab.len(), 5);

    // Verify order after extending - elements are in reverse order of insertion
    // since push_front is used internally by extend
    let items: Vec<_> = slab.iter().copied().collect();
    assert_eq!(items, vec![5, 4, 3, 2, 1]);
}

#[test]
fn test_clear_operation() {
    let mut slab = Slab::with_capacity(3).unwrap();

    // Add elements
    let _a = slab.push_front(4).unwrap();
    let _b = slab.push_front(5).unwrap();
    let _c = slab.push_front(6).unwrap();

    assert_eq!(slab.len(), 3);
    assert!(slab.is_full());

    // Clear the slab
    slab.clear();

    // Verify it's empty
    assert_eq!(slab.len(), 0);
    assert!(slab.is_empty());
    assert!(!slab.is_full());

    // Add new elements
    let x = slab.push_front(7).unwrap();
    let y = slab.push_front(8).unwrap();
    let z = slab.push_front(9).unwrap();

    // Verify slab state
    assert_eq!(slab.len(), 3);
    assert!(slab.is_full());

    // Verify access to new elements
    assert_eq!(*slab.get(x).unwrap(), 7);
    assert_eq!(*slab.get(y).unwrap(), 8);
    assert_eq!(*slab.get(z).unwrap(), 9);
}
