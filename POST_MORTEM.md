I'm getting tired of the friction of the Rust language. I should really be finding another option.

- I love the typing, I can organize code around types and implement/derive traits, match on enum variants and extract typed data from the variants
- The compiler and linter being able to suggest code changes is great, on top of having understandable messages
- I miss just throwing errors. Rust is all about handling errors, but that requires so many error types to define and name (naming things is one of those top 3 challenges of programming!) or convert from other types and to handle them through Result types, which can all break down to putting them in a Box to not think about yet another type to wrap errors inside. I was willing to entertain error types for parsing for better error feedback, but for speed it was just more appealing to set up solutions to panic. That's the friction: Rust error hanlding is great for robust code, not for code to implement within a day for a puzzle.
- If I jump ship to another language, I'm going to want substitutes for some of my regular use stuff: representing (x,y) and offset vectors that do math operations, matrixes for solving systems of constraints, graphs, queues (linear and sorted); method chains for iteration, mapping, filtering, and more

Cursory discovery suggests Kotlin could be a good option. Their docs even have [learning material for AoC](https://kotlinlang.org/docs/advent-of-code.html) with a GitHub template.

---

Configuring the release build to check overflow in math was liberating and useful, cut down on all the Option I would have handled by panicking

I was able to migrate some common parsing error types to the parsing lib module, should be open to more opportunities for reusable errors

From the friction of a generically typed source error and trying to assing a Box of Error during day 5, I had settled on changing the source to a Box rather than trying to support a generic type. Something I could have done was make a newtype around Box (like `BoxedError(Box<dyn Error>)`) that can implement Error since Box doesn't (or derive `thiserror::Error` which can handle Box as source as long as it explicitly sees that concrete type). I just didn't go that way because that would require more work. And if that newtype exists, the generic type param can default to it (`struct MyError<E = BoxedError>`) and an extra constructor can be made to accept a Box'd error in parallel with the existing constructor from a type implementing Error. But then with two constructors that could baloon to two variants each of involved helper code.
