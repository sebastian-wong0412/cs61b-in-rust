# HW02 · Loops and strings

**Week 1 · 60 minutes.** We'll print a triangle, make it taller, and then work with words. Start in `coursework/assignments/hw02`. Open `src/main.rs` and click **Run** beside `main` to try the sample calls. Write your four functions in `src/lib.rs`.

## Warm-up · What stays on one line? (5 minutes)

Try `print!("sun");` followed by `println!("rise");` in `main`. Will you see one line or two? Run it to find out. Then try this loop.

```rust
for _ in 0..3 {
    print!("+");
}
println!();
```

The range visits 0, 1 and 2. The underscore means the body does not need the counter. Change 3 to 1 and predict again.

## 1 · Five rows (10 minutes)

Write `star_triangle_5()`. Print the picture below, with exactly five characters on each line. Count the spaces **before** the first star. You can use five print statements for now.

```text
    *
   **
  ***
 ****
*****
```

## 2 · Any height (15 minutes)

Now write `star_triangle(rows)`. This time you won't know the height in advance. For a height of three, how many spaces and stars belong on each row? Which number goes up by one? Which goes down?

Try `for row in 1..=3 { println!("{}", row); }` in `main`. You'll see 1, 2 and 3 on separate lines because `..=` includes the last number. Use `rows` as your upper limit. Each line should be `rows` characters wide. If `rows` is zero, print nothing.

```text
  *
 **
***
```

## 3 · Count down as you read (15 minutes)

Write `print_indexed(word)`. After each letter, print how many letters are still to come. For `"owl"`, there are two letters after o, one after w, and none after l. The output is `o2w1l0` on one line.

**Hint.** `print!("{}{}", 'z', 7);` prints `z7` without starting a new line. All inputs here are ASCII letters, so `word.len()` counts the letters. Try `for letter in word.chars()` and a mutable counter. Should you decrease it before or after you print? Test one letter and an empty word.

## 4 · Build a new word (15 minutes)

Write `double_up(word)`. This time the caller needs a string back. For `"go"`, return `"ggoo"`. Try these two operations before writing your loop.

```rust
let mut label = String::new();
label.push('x');
assert_eq!(label, "x");
```

The starter supplies the function headings. `&str` lets you read the input word and `String` holds the text you build. Once the two-letter example works, try an empty word. In the dashboard choose **Run checks** to check each of the four exercises independently.

[Berkeley HW02 · Java Intro](https://sp26.datastructur.es/homeworks/hw02/)
