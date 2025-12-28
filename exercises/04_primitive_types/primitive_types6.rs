fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    #[test]
    fn indexing_tuple() {
        let numbers = (1, 2, 3);

        // TODO: Use a tuple index to access the second element of `numbers`
        // and assign it to a variable called `second`.
        let second = numbers.1;

        // TODO: Write a array called array10 that contains the integers from 1 to 10
        let array10 = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

        // TODO: Write a function called cats it should return a string that says "miauw!" times 10
        fn cats() -> String {
            "miauw! ".repeat(10)
        }

        assert_eq!(second, 2, "This is not the 2nd number in the tuple!");
    }
}
