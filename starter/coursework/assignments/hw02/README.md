# HW02 · Loops and strings

**Week 1 · 60 minutes.** Bring the Run button and prediction habit from HW01. You will print a picture, change its size, label letters and return a new word. Open `src/main.rs` in your IDE and click Run beside `main`. The sample calls are supplied. Edit the four function bodies in `src/lib.rs`.

## Warm-up · What stays on one line? (5 minutes)

In `main`, try `print!("sun");` followed by `println!("rise");`. Predict the number of lines and run it. Next try this loop:

```rust
for _ in 0..3 {
    print!("+");
}
println!();
```

The range visits 0, 1 and 2. The underscore means the body does not need the counter. Change 3 to 1 and predict again.

## 1 · Five rows (10 minutes)

Implement `star_triangle_5()`. Print five right-aligned rows. Each has width five, with spaces on the **left** and stars on the right. The first row has four spaces and one star. The fifth row has five stars. Begin with the first and last lines. You may use five print statements for this first version.

## 2 · Any height (15 minutes)

Implement `star_triangle(rows)`. Draw the three-column case below. Under it, write the number of spaces and stars in each row. Which count goes up by one? Which goes down? Use those counts in a loop. To give each row a number, try `for row in 1..=3 { println!("{}", row); }` in `main`. The `=` includes 3, so the output is 1, 2, 3 on separate lines. Now use `rows` for the upper bound. Height zero prints no rows.

```text
  *
 **
***
```

## 3 · Count down as you read (15 minutes)

Implement `print_indexed(word)`. For `"owl"`, print `o2w1l0` on one line. Keep the letters in reading order. For example, `print!("{}{}", 'z', 7);` writes `z7` without starting a new line. A letter's number is how many letters follow it. Inputs contain only ASCII letters, so `word.len()` gives the number of letters. Use `for letter in word.chars()` to visit them. A mutable counter can start at the length and decrease inside the loop. Try one letter and the empty word.

## 4 · Build a new word (15 minutes)

Implement `double_up(word)`. Return the new text so another caller can use it. For `"go"` the result is `"ggoo"`. Here are the two string operations you need:

```rust
let mut label = String::new();
label.push('x');
assert_eq!(label, "x");
```

The starter supplies the function headings. `&str` lets you read the input word and `String` holds the text you build. Once the two-letter example works, try an empty word. In the dashboard choose **Run checks** to check each of the four exercises independently.

[Berkeley HW02 · Java Intro](https://sp26.datastructur.es/homeworks/hw02/)
