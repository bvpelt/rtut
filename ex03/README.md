# Variables

## Primitive Types

| C# Type | Rust Type	| Size	  | Range           |
|---------|-------------|---------|-----------------|
| byte	  | u8	        | 8 bits  | 0 to 255        |
| sbyte	  | i8	        | 8 bits  | -128 to 127     |
| short	  | i16	        | 16 bits | -32768 to 32767 |
| ushort  | u16	        | 16 bits | 0 to 65,535     |
| int	  | i32	        | 32 bits | -2³¹ to 2³¹-1   |
| uint	  | u32	        | 32 bits | 0 to 2³²-1      |
| long	  | i64	        | 64 bits | -2⁶³ to 2⁶³-1   |
| ulong	  | u64	        | 64 bits | 0 to 2⁶⁴-1      |
| float	  | f32	        | 32 bits | IEEE 754        |
| double  | f64	        | 64 bits | IEEE 754        |
| bool	  | bool	    |  1 bit  | true/false      | 
| char	  | char        | 32 bits | Unicode scalar  |

## Strings

When to use

| Scenario                        | Use	   | C# Equivalent                |
|---------------------------------|--------|------------------------------|
| String literals                 | &str   | string literal               |
| Function parameters (read-only) | &str   | string or ReadOnlySpan<char> |
| Owned, mutable strings          | String | StringBuilder                |
| Return owned strings            | String | string                       |


## Traits


| C#	                    | Rust	           | Output                 |
|---------------------------|------------------|------------------------|
| Console.WriteLine(x)	    | println!("{x}")  | Display formatting     |
| $"{x}" (interpolation)    | format!("{x}")   | Returns String         |
| x.ToString()	            | x.to_string()	   | Requires Display trait |
| Override ToString()	    | impl Display	   | User-facing output     |
| Debugger view	            | {:?} or dbg!(x)  | Developer output       |
| String.Format("{0:F2}", x)| format!("{x:.2}")| Formatted String       |
| Console.Error.WriteLine	| eprintln!()	   | Write to stderr        |

## Casting

| C#	                  | Rust	                  | Notes                          |
|-------------------------|---------------------------|--------------------------------|
| (int)x                  | x as i32                  | Truncating/wrapping cast       |  
| Implicit widening	      | Must use as               | No implicit numeric conversion |
| Convert.ToInt32(x)      | i32::try_from(x)          | Safe, returns Result           |
| int.Parse(s)	          | s.parse::<i32>().unwrap() | Panics on failure              |
| int.TryParse(s, out n)  | s.parse::<i32>()          | Returns Result<i32, _>         |
| (Dog)animal	          | Not available             | Use enums or Any               |
| as Dog / is Dog	      | downcast_ref::<Dog>()     | Via Any trait; prefer enums    |

