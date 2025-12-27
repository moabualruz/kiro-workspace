pub mod Binary {
    pub fn search<T, F>(array: &[T], id: &str, compare: F) -> (bool, usize)
    where
        F: Fn(&T) -> String,
    {
        let mut left = 0;
        let mut right = array.len() as isize - 1;

        while left <= right {
            let mid = left + (right - left) / 2;
            let mid_id = compare(&array[mid as usize]);

            if mid_id == id {
                return (true, mid as usize);
            } else if mid_id < id.to_string() {
                left = mid + 1;
            } else {
                right = mid - 1;
            }
        }

        (false, left as usize)
    }

    pub fn insert<T, F>(mut array: Vec<T>, item: T, compare: F) -> Vec<T>
    where
        F: Fn(&T) -> String,
    {
        let id = compare(&item);
        let mut left = 0;
        let mut right = array.len();

        while left < right {
            let mid = left + (right - left) / 2;
            let mid_id = compare(&array[mid]);

            if mid_id < id {
                left = mid + 1;
            } else {
                right = mid;
            }
        }

        array.insert(left, item);
        array
    }
}
