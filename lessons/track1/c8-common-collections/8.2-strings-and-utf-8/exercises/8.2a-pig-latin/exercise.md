# Pig Latin

Write pig_latin(word) that turns one word into Pig Latin.

Specification:
- word is a &str; return a String.
- A word starting with a vowel (a, e, i, o or u, in either case) gets "-hay" added: apple becomes apple-hay.
- Any other word moves its first letter to the end, after a dash, and adds "ay": first becomes irst-fay.
- The first letter may take more than one byte, like é.

Examples:
- pig_latin("first") returns "irst-fay"
- pig_latin("apple") returns "apple-hay"
- pig_latin("Apple") returns "Apple-hay"

Edge cases: pig_latin("élan") returns "lan-éay" (é isn't in the vowel list), and pig_latin("") returns "".

## Hints

- word.chars().next() gives the first letter as an Option<char>; let...else handles the empty word.
- c.to_ascii_lowercase() lets one check cover upper and lower case.
- &word[c.len_utf8()..] is the rest of the word: c.len_utf8() is how many bytes the first letter takes.

## Explanation

Slicing with &word[1..] works for "first" but panics for "élan", because é takes two bytes and index 1 is in the middle of it. chars() and len_utf8() work in letters, not bytes, which is what lesson 8.2 is about.
