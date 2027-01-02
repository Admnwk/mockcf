# Is Blood faster than Rust?

[Português](BENCHMARK.pt-BR.md)

**Here, it depends on what you ask for.** With a single person, each one wins some tests: on Linux, Blood writes and builds PDFs faster;
on Windows, the PDF goes to Rust, and saving a contact is a tie. Rust opens the list much faster on both. With 50,000 contacts and 5 to
50 people at the same time, the Rust server handles 3.7 to 5.9 times as many requests. Inside the browser, the rules in Rust run 3 to 4
times faster, and the ones in Blood are less than half the size to download.

Measured on January 1, 2027, with **Blood 0.0.30** and **Rust 1.101.0**. Blood is pre-alpha and changes almost every day: each number
holds for that version. These are two whole programs, with each one's libraries, and not two languages in general. The rules, written
before the first measurement, are in [METODOLOGIA.md](METODOLOGIA.md), in Portuguese, like the full tables.

## With several people

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmark/2027-01-01-com-pdf/pessoas-escuro.en.svg">
  <img src="benchmark/2027-01-01-com-pdf/pessoas-claro.en.svg" alt="Requests per second in Rust and in Blood with 1, 5, 15 and 50 people">
</picture>

The Rust server spreads the requests across the cores; the Blood one serves them in a single loop, and so it stays in the same place with
1 or with 50 people. That is part of the difference, not all of it: pinned to **one core**, Rust still handles 128 requests per second
against 70 on Linux, and 69 against 38 on Windows.

In real use, with a pause between one request and the next, what people feel is the wait:

| 15 people, 50,000 contacts | Rust | Blood |
|---|---:|---:|
| median wait (p50), Linux | **1.5 ms** | 44 ms |
| bad wait (p95), Linux | **60 ms** | 115 ms |
| median wait (p50), Windows | **4.0 ms** | 183 ms |
| bad wait (p95), Windows | **112 ms** | 314 ms |

With 50 people, the median wait in Blood reaches almost half a second on Linux and 1.3 seconds on Windows. In Rust, it stays at 2.5 and
78 ms.

## Reading, one person

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="benchmark/2027-01-01-com-pdf/leituras-escuro.en.svg">
  <img src="benchmark/2027-01-01-com-pdf/leituras-claro.en.svg" alt="Time of each read in Rust and in Blood with 50,000 contacts">
</picture>

* **The first page is where Blood loses the most:** 23 times on Linux and 28 on Windows. On Linux, with 1,000 contacts it takes 0.75 ms;
  with 50,000, 26. In Rust, it goes from 0.55 to 1.1.
* **Blood wins searches that scan everything:** by phone and with no match, by 1.4 to 2.6 times, and the summary.
* **Opening one contact depends on the system:** Blood is 2.4 times faster on Linux, and Rust, 3.2 times on Windows.

## Writing

| 50,000 contacts in the database | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| create a contact (p50) | 0.45 ms | **0.32 ms** | 3.4 ms | 3.1 ms (tie) |
| change a contact (p50) | 0.34 ms | **0.25 ms** | 3.2 ms | 3.0 ms (tie) |
| enter 2,000 contacts, 8 people | 0.73 s | **0.55 s** | 8.7 s | **7.4 s** |
| database on disk, at the end | 14.3 MB | **11.0 MB** | 14.3 MB | **11.0 MB** |

On Linux, Blood writes 1.3 to 1.4 times faster. Both wait for the disk to confirm each write.

## The PDF report

| the whole contact list | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| 1,000 contacts, 22 pages (p50) | 20 ms | **7.5 ms** | **23 ms** | 60 ms |
| 50,000 contacts, 1,043 pages (p50) | 0.85 s | **0.40 s** | **1.2 s** | 3.0 s |
| peak memory, 50,000 | **68 MB** | 334 MB | **37 MB** | 187 MB |
| file size, 50,000 | 3.7 MB | **3.2 MB** | 3.7 MB | **3.2 MB** |

* **Blood does more, and on Linux it still finishes first.** It reads HTML and CSS and lays out the page, in 2.1 times less time than Rust,
  which only draws. On Windows it is the other way around: Rust finishes 2.5 times sooner. On both systems Blood asks for 5 times more
  memory.
* **Whoever uses the program while the report is being built, with 50,000 contacts:** half of the contacts open in about 1 ms or less, on
  both servers and both systems. In Rust, the bad wait (p95) also stays below 1 ms. In Blood, it goes to 95 ms on Linux and to about 2.4 s
  on Windows: reading the 50,000 contacts takes up its only database connection. On Windows that number exists in only 9 of the 10 rounds,
  and so it has no verdict in the full table.

## Memory and startup

| | Linux, Rust | Linux, Blood | Windows, Rust | Windows, Blood |
|---|---:|---:|---:|---:|
| idle, with 1,000 contacts | 13.6 MB | **10.5 MB** | 10.3 MB | 10.4 MB (tie) |
| peak of one person reading 50,000 | **30 MB** | 67 MB | **22 MB** | 112 MB |
| peak with up to 50 people | **49 MB** | 57 MB | 47 MB | 49 MB (tie) |
| start to 1st response, with 1,000 | 42 ms | **4 ms** | 53 ms | **18 ms** |
| start to 1st response, with 50,000 | 42 ms | **22 ms** | **53 ms** | 137 ms |

Blood's startup time grows with the database, and Rust's does not.

Memory here is everything the process takes up. In the [comparison](COMPARATIVO.md) it is only the private part, with a database of 45
contacts, and so it is smaller.

## Without the database

The database is not the same program: Rust uses the official SQLite, written in C, and Blood, an SQLite written in Blood. To see the rest:

* **Only the rules** (cleaning up text, removing accents, validating a phone number and a postal code, counting pages): on Linux, Rust wins
  5 of the 6, by 1.4 to 2.1 times, and Blood wins the page count, by 1.2. On Windows, Rust wins 2, Blood, 1, and 3 are a tie.
* **HTTP without a database, one person:** Blood wins on Linux, by 1.2 to 1.3 times. On Windows, a tie.
* **HTTP without a database, 15 people with no pause:** Rust handles 1.5 to 1.6 times more on Linux, and on Windows it is a tie. In every
  case Blood uses 1.8 to 2.7 times less processor time per request.

In other words: the part of Blood that serves the network is good. What holds it back here shows up when the large database and several
people come in.

## In the browser

The same rules, compiled to WebAssembly and running in Chrome 159: it is what a web page would use to check what is being typed with the
server's own code, without asking the server.

| | Rust | Blood |
|---|---:|---:|
| module size | 194 KB | **104 KB** |
| size with gzip, which is what gets downloaded | 90 KB | **39 KB** |
| clean up a text, Linux | **194 ns** | 766 ns |
| prepare the search text, Linux | **454 ns** | 1,719 ns |
| validate a name, Linux | **127 ns** | 402 ns |
| validate a phone number, Linux | **733 ns** | 2,585 ns |
| validate a postal code, Linux | **478 ns** | 1,630 ns |
| count the pages, Linux | 1.5 ns | 1.6 ns (tie) |

On Windows the winners are the same, with almost the same numbers.

* **In the text rules, Rust is 3.2 to 4 times faster.** Outside the browser the difference was 1.4 to 2.1 on Linux: it is Blood that loses
  more by going into it. We did not look into why.
* **The Blood module is 2.3 times smaller to download.** Part of that is the accent table: Rust's comes from a library, with more than this
  program uses.
* **Compiling for size hardly helps:** the module shrinks 2% in Rust and 6% in Blood, already with gzip. In exchange, the text rules in
  Rust take twice as long, and the page count, 5.5 times longer.
* **For a web page, speed does not decide here:** the slowest rule takes less than 3 thousandths of a millisecond, and nobody notices.
  What people feel is the size, on a slow network.

## What this does not prove

* **That one language is faster than the other.** Both servers are ours, and both can be improved: Blood's first page should not get slower
  when the database grows, and the PDF in Rust was not tuned.
* **That nobody touched anything after seeing numbers.** A rehearsal showed that the Blood server stopped answering while it built a report.
  It was our own bug; it was fixed, and everything was measured again. Apart from that, nothing was adjusted. It is noted at the end of the
  [methodology](METODOLOGIA.md#mudanças-nesta-página).
* **The times on your machine.** These are GitHub virtual machines, with 4 cores and 16 GB, and each group of tests ran on one of them.
  Compare the two sides of a row, and not rows from different groups.
* **Anything about the GPUI window or the phone.** They have not been measured yet.
* **How long the module takes to open in the browser**, or how much it costs to pass the text from JavaScript to it. Those were not measured
  either.

## All the numbers

There are 320 rows: Rust wins 187, Blood, 85, and 37 are a tie. Another 11 have no verdict, because some round did not have enough requests.
No test was voided by a wrong answer. The score is not a grade: there are many more rows with several people than with writes.

They come from two runs on the same day:

| | the servers | the rules, inside and outside the browser |
|---|---|---|
| tables, with the lowest and highest round and the processor | [TABELAS.md](benchmark/2027-01-01-com-pdf/TABELAS.md) | [TABELAS.md](benchmark/2027-01-01-navegador/TABELAS.md) |
| raw data, one row per round | [folder](benchmark/2027-01-01-com-pdf) | [folder](benchmark/2027-01-01-navegador) |
| run on GitHub | [53141867742](https://github.com/Admnwk/mockcf/actions/runs/53141867742) | [53151784418](https://github.com/Admnwk/mockcf/actions/runs/53151784418) |
| commit | `5ed5f37` | `94050dc` |

* **The rules from the first run no longer count.** The measuring program got in the way of the Rust side only, in the page count, and gave
  Blood an advantage of 1.7 on Linux that was really 1.2. It is noted in the [methodology](METODOLOGIA.md#mudanças-nesta-página).
* [The previous measurement](benchmark/2027-01-01), from the same day, before the PDF and the fix in Blood. GitHub's machines change from one
  run to the next: compare the two sides of one measurement, and not one measurement with another.

To repeat it: `gh workflow run medida.yml -f rodadas=10` in a copy of the repository (and `-f grupos='["navegador"]'` for just one part), or
`mockcf-medida medir --help` on your machine.

**Versions that waited out the 3 days** of protection against hijacked packages: in the Rust server, `bitflags`, `hyper-util`, `ryu`,
`serde_json`, `smallvec`, `syn`, `thiserror` and the `wasm-bindgen` family, all one to three fixes behind the latest. `matchit` is held by
`axum`.
