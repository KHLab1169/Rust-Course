"""Dependency order, chapters 4-7 practice."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from specedit import edit_block
F1, F2 = "rs_practice1.py", "rs_practice2.py"

edit_block(F1, "4.4", "Slices of text and numbers", [
    ("    match text.find(['.', '!', '?']) {\n        Some(i) => text[..=i].trim(),\n        None => text.trim(),\n    }\n",
     "    for (i, &byte) in text.as_bytes().iter().enumerate() {\n        if byte == b'.' || byte == b'!' || byte == b'?' {\n            return text[..=i].trim();\n        }\n    }\n    text.trim()\n"),
    ("\"text.find(['.', '!', '?']) finds the first of several characters and gives its byte position.\"",
     "\"Walk the bytes like first_word in the lesson: for (i, &byte) in text.as_bytes().iter().enumerate(), and compare byte with b'.', b'!' and b'?'.\""),
    ("\"&text[..=i] includes the character at i.\"", "\"When you find one, return text[..=i].trim(): ..= includes the character at i. After the loop, return text.trim().\""),
])

edit_block(F1, "5.3", "A stopwatch with methods", [
    ("- fastest(&self) returns the shortest lap as Option<u32>, None if there are no laps.", "- fastest(&self) returns the shortest lap as a u32, or 0 if there are no laps."),
    ("total() is 1750 and fastest() is Some(850)", "total() is 1750 and fastest() is 850"),
    ("a new stopwatch has total 0 and fastest None.", "a new stopwatch has total 0 and fastest 0."),
    ("    fn fastest(&self) -> Option<u32> {\n        todo!()", "    fn fastest(&self) -> u32 {\n        todo!()"),
    ("r'''#[derive(Default)]\nstruct Stopwatch", "r'''struct Stopwatch"),
    ("        self.laps.iter().sum()\n", "        let mut sum = 0;\n        for ms in &self.laps {\n            sum += ms;\n        }\n        sum\n"),
    ("    fn fastest(&self) -> Option<u32> {\n        self.laps.iter().copied().min()\n",
     "    fn fastest(&self) -> u32 {\n        if self.laps.is_empty() {\n            return 0;\n        }\n        let mut best = self.laps[0];\n        for &ms in &self.laps {\n            if ms < best {\n                best = ms;\n            }\n        }\n        best\n"),
    ('assert_eq!(w.fastest(), Some(850), "fastest of 900, 850, 870");', 'assert_eq!(w.fastest(), 850, "fastest of 900, 850, 870");'),
    ("assert_eq!((w.total(), w.fastest(), w.laps()), (0, None, 0));", "assert_eq!((w.total(), w.fastest(), w.laps()), (0, 0, 0));"),
    ('("self.laps.iter().copied().min()", "self.laps.iter().copied().max()")', '("if ms < best", "if ms > best")'),
    ('"iter().sum() adds up; iter().copied().min() gives an Option."', '"for ms in &self.laps walks the laps without taking them out of the struct; keep a running total, or the best lap so far (start it at self.laps[0] after checking is_empty)."'),
    (" clippy suggests Default whenever there is a new() with no arguments, hence the derive.", ""),
])

edit_block(F2, "6.2", "Roman numerals", [
    ("    let values: Option<Vec<u32>> = s.chars().map(roman_value).collect();\n    let values = values?;\n    let mut total = 0;\n    for (i, &v) in values.iter().enumerate() {\n        match values.get(i + 1) {\n            Some(&next) if next > v => total -= v as i64,\n            _ => total += v as i64,\n        }\n    }\n    Some(total as u32)\n",
     "    for c in s.chars() {\n        if roman_value(c).is_none() {\n            return None; // one bad character spoils the whole numeral\n        }\n    }\n    let mut total = 0;\n    let mut previous = 0; // the value just to the right\n    for c in s.chars().rev() {\n        let value = roman_value(c).unwrap(); // safe: every character was checked above\n        if value < previous {\n            total -= value;\n        } else {\n            total += value;\n        }\n        previous = value;\n    }\n    Some(total)\n"),
    ('("Some(&next) if next > v", "Some(&next) if next >= v")', '("if value < previous", "if value <= previous")'),
    ('["Collecting an iterator of Option values into Option<Vec<u32>> gives None if any one is None.", "The ? operator returns None early from a function that returns Option.", "Look at the next value with values.get(i + 1), which is None at the end."]',
     '["Walk the numeral from right to left with s.chars().rev(), remembering the previous value.", "A value smaller than the one to its right is subtracted (the I in IV), otherwise it is added.", "If roman_value gives None for any character, return None first: check every character with roman_value(c).is_none(). After that, roman_value(c).unwrap() is safe."]'),
    ("Collecting into Option<Vec<_>> is a compact way to say \\\"all or nothing\\\", and ? ends the function as soon as something is invalid. A match with a guard handles the subtract rule and the last character in one place.",
     "Reading from the right makes the subtract rule a single comparison with the previous value. Checking every character first means the second loop can unwrap safely, and a half-converted total never escapes."),
])

edit_block(F2, "7.4", "Modules that use each other", [
    ("        items.iter().map(|i| i.price_with_tax() * f64::from(i.qty)).sum()\n",
     "        let mut total = 0.0;\n        for i in items {\n            total += i.price_with_tax() * f64::from(i.qty);\n        }\n        total\n"),
    ('"map each item to its value and sum() the results."', '"Loop over items and add price_with_tax() * f64::from(qty) to a total that starts at 0.0."'),
])
print("ch4-7 specs edited")
