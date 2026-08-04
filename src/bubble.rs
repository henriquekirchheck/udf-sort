pub fn bubble_sort<T: PartialOrd>(input: &mut [T]) {
    if input.len() < 2 {return;}
    
    let input_len = input.len();

    for i in (0..input_len).rev() {
        let mut has_swapped = false;
        for j in 0..i {
            if input[j] > input[j + 1] {
                input.swap(j, j + 1);
                has_swapped = true;
            }
        }
        if !has_swapped {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble() {
        let mut vector_in = vec![30, 10, 20, 11, 24, 44, 12, 11];
        bubble_sort(&mut vector_in);
        debug_assert_eq!(vector_in, vec![10, 11, 11, 12, 20, 24, 30, 44]);
    }
    #[test]
    fn test_bubble_empty() {
        let mut vector_in:Vec<i32> = vec![];
        bubble_sort(&mut vector_in);
        debug_assert_eq!(vector_in, &[]);
    }
    #[test]
    fn test_buble_len() {
        let mut vector_in = vec![1];
        bubble_sort(&mut vector_in);
        debug_assert_eq!(vector_in, vec![1]);
    }
}