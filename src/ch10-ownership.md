# Understanding Ownership

## Memory

Memory (RAM) is a limited resource, and non-trivial programs need to use it
sparingly. C and C++ require the programmer to explicitly allocate memory and
reclaim it for use, which is tedious and error-prone. Java and Python free the
programmer from thinking about memory management by using garbage collection, at
the cost of some runtime performance and behavior that can seem surprising. Rust
uses an abstraction called **Ownership** to solve the problem of memory
management without using a garbage collector, and without requiring the
programmer to explicitly allocate and free memory.

To understand Ownership, it is necessary to understand the abstractions of the
**stack** and the **heap**, and how they emerge from the layered nature of
memory as programs see it.

### Layer 1: CPU

The CPU knows about two kinds of storage: registers and RAM---a flat array of
bytes. CPU instruction sets provide instructions for:

- reading data from RAM into registers
- performing operations on the data in the registers
- writing data from registers back to RAM

Most CPUs have built-in support to treat a portion of the memory as a "stack".
Compilers and runtimes can use this built-in support to efficiently allocate and
reclaim memory required for the local variables of function calls.

### Layer 2: OS

With support from the CPU, the OS manages the RAM used by processes. The OS
gives each process the illusion of a private, contiguous address space called
**virtual memory**, divided into contiguous, fixed-sized "pages". The OS and CPU
ensure a process cannot access memory not allocated to it. If a process's code
attempts to access an unauthorized address, the CPU detects is and sends a
hardware level "fault" message to the OS. The OS typically termintes the process
and reports a "segmentation fault" to the user.

When the OS starts a thread, it gives it some initial memory. A part of that
memory is reserved for that thread's stack. Exceeding the reserved ceiling
triggers a stack overflow and terminates the process. The stack's size is fixed
at start time; a thread cannot expand it subsequently. All the other memory
available to the thread is the "heap".

When a process needs more memory, it can request it from the OS, which then
manipulates its virtual memory and authorizes it to be able to use more physical
RAM.

### Layer 3: Language

The OS allocates memory in coarse-grained pages rather than small, arbitrary
byte counts. Managing smaller allocations is the responsibility of a **memory
allocator** residing within the process. The allocator requests large regions of
memory from the OS, makes smaller allocations from it for individual requests
within the process, and maintains internal bookkeeping to track which regions
are currently in use and which are available for reuse. The allocator is
provided by the programming language toolchain/libraries (e.g., `libc`,
`jemalloc`), or the runtime (e.g., CPython, JVM).

On top of the OS and the allocator, programming languages present different
abstractions of the stack and the heap:

- **C** has no runtime and no garbage collector, but does provide an allocator.
  Local variables reside directly on the native OS thread stack, and the
  programmer interacts with the allocator directly (`malloc`, `realloc`, `free`,
  etc.) to manage heap memory.
- **Java** runs on a virtual machine (JVM) with a garbage collector. Primitive
  values and object references reside on the JVM's per-thread stack, while all
  objects reside on the heap managed by the JVM.
- **Python** uses a runtime with a garbage collector. The stack is used for the
  Python runtime's own calls, not for Python code. Every Python
  value---including integers, strings, lists, and objects---is allocated on the
  heap; local variables in Python code are references to those heap objects.
- **Rust** operates at the same level as C, with no garbage collector and no
  heavy runtime. Local variables---including primitives, structs, arrays, and
  pointers---reside directly on the native OS thread stack. Data is placed on
  the heap only when the programmer uses a heap-allocating type (such as `Box`,
  `Vec`, or `String`), which interacts with the allocator under the hood.

### Managing Memory

Allocating/reclaiming memory on the stack is efficient because it is strictly
LIFO (Last-In, First-Out) and has support from the CPU: pushing a function's
local variables onto the stack and popping them upon return requires only
adjusting the stack pointer. However, this efficiency imposes two constraints.
First, every value stored on the stack must have a fixed size known at compile
time. Second, a value on the stack cannot outlive the function call; once the
function returns, its stack frame is reclaimed.

The heap exists to overcome these constraints. Data whose size is unknown at
compile time, data that must grow dynamically, or data that must outlive the
function that created it must be allocated on the heap; a small, fixed-size
"pointer" to the heap memory (often augmented with metadata such as length and
capacity) resides on the stack.

Languages like C require the programmer to explicitly tell the allocator when
some piece of previous allocated memory should be "free'd" (i.e., marked for
reuse), giving them fine-grained control over memory use. However, programmers
are prone to making three well-known classes of errors:

- **Memory leaks:** failing to free heap memory that is no longer needed,
  preventing it from being reused.
- **Use-after-free:** continuing to access a pointer after its underlying heap
  memory has been freed. Because the OS may still consider the surrounding
  memory page validly mapped to the process, this error often does not trigger a
  segmentation fault, instead silently reading or corrupting unrelated data.
- **Double-free:** freeing the same heap allocation more than once, which
  corrupts the allocator's internal bookkeeping and can lead to crashes or
  security vulnerabilities.

In Java and Python, the garbage collector tracks "reachable" objects, and
reclaims unused heap memory automatically from objects that have become
"unreachable", at runtime. The garbage collector runs periodically, and is also
triggered when memory is running "low" during an allocation request. This incurs
performance overhead. Garbage collectors also tend to require significant memory
for bookkeeping. For many applications, these overheads well worth the memory
safety they provide.

But for some applications, garbage collection is not acceptable.

## Ownership

Rust's **Ownership** abstraction is intended to solve the problem of managing
memory without using garbage collection, while preventing the common programming
mistakes mentioned above. Rust does two things:

- *At compile time*, the compiler automatically inserts the code required to
free heap memory at certain points, saving the programmer from having to
remember to free memory manually
- At the language level, Rust enforces some rules so that the programmer cannot
  commit the *use-after-free* and *double-free* errors.

Rust's *ownership* abstraction is the sum of these rules. They take some getting
used to, because few other languages have a similar concept.

*Caveat:* Rust considers memory leaks to be a less severe class of error than
  use-after-free and double-free, and does not go all-out to prevent all memory
  leaks. It *is* possible to leak memory in Rust programs, via:

- using constructs like `Box::leak` in `unsafe` code blocks, to bypass the Rust
  compiler's ownership rules, and then inadvertently forgetting to free memory
- Using Rust's facilities for runtime reference checking (`Rc`), and
  accidentally creating reference cycles.

## Notes: `const` and `static`

> [!NOTE]
> Values named by `static` declarations do not live on the stack or the heap,
> but in dedicated areas of the process.

> [!NOTE]
> Values named by `const` declarations do not have a fixed storage location at
> all: when the compiler sees a `const` value, it can put it in a register,
> temporarily on the stack, or use it to compute some other value and not put it
> in memory at all.
