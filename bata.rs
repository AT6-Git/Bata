
use std::env;
use std::io::{self, IsTerminal, Write};
use std::process;
use std::thread;
use std::time::{Duration, Instant};

// ============================================================
// BATA - BATARONG
// ============================================================
//
// Version: 2.0
// Language: Rust
// Author: AT6-Git
//
// Batarong is everyone's favorite dancing triangle.
// No one knows who truly made it.
// But it is still roaming the world.
//
// ============================================================


// ============================================================
// APPLICATION INFORMATION
// ============================================================

const APP_NAME: &str = "Bata";
const APP_VERSION: &str = "2.0";
const APP_AUTHOR: &str = "AT6-Git";


// ============================================================
// CONFIGURATION
// ============================================================

struct Config {
    fps: f64,
    hide_cursor: bool,
    clear_on_start: bool,
    clear_on_exit: bool,
    looping: bool,
    reverse: bool,
    show_information: bool,
    show_frame_counter: bool,
    debug: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fps: 4.0,
            hide_cursor: true,
            clear_on_start: true,
            clear_on_exit: false,
            looping: true,
            reverse: false,
            show_information: false,
            show_frame_counter: false,
            debug: false,
        }
    }
}


// ============================================================
// TERMINAL COLORS
// ============================================================

mod colors {
    pub const RESET: &str = "\x1b[0m";

    pub const BLACK: &str = "\x1b[30m";
    pub const RED: &str = "\x1b[31m";
    pub const GREEN: &str = "\x1b[32m";
    pub const YELLOW: &str = "\x1b[33m";
    pub const BLUE: &str = "\x1b[34m";
    pub const MAGENTA: &str = "\x1b[35m";
    pub const CYAN: &str = "\x1b[36m";
    pub const WHITE: &str = "\x1b[37m";

    pub const BRIGHT_BLACK: &str = "\x1b[90m";
    pub const BRIGHT_RED: &str = "\x1b[91m";
    pub const BRIGHT_GREEN: &str = "\x1b[92m";
    pub const BRIGHT_YELLOW: &str = "\x1b[93m";
    pub const BRIGHT_BLUE: &str = "\x1b[94m";
    pub const BRIGHT_MAGENTA: &str = "\x1b[95m";
    pub const BRIGHT_CYAN: &str = "\x1b[96m";
    pub const BRIGHT_WHITE: &str = "\x1b[97m";
}


// ============================================================
// ANIMATION FRAMES
// ============================================================

const FRAME_ONE: &str = r#" ]]])]]]]]])]]]])]]]])]}@@  >))[[]])]]]][]]]][]])))
 ]]]]]]]]]]]]][][]]][]@@> :=*[%]]}]]]]]]]]]]]))])])
 ]]]]}#%%}]]])]]]]]]#@@   +***)*<[}]]]))]]<))]]))])
 [%@#+ : >)<<)))))}%@   ]<*   =*:<]}[)>>>>>)))<)))<
 }>  @@@@%><**==+]@* @@@@@]>@@@##)**++<)))<=-+*<<))
   )@@@@@%@@@@@@@@   %@}}##)@@@[#})%@@@@@@@@@@#)[}]
 <) [<  ->)<++:=+>>+-  -][##}]]#))<=}<*==- >@@@)<<[
 #}}[}}%#}]][[}}@}#}])+        ==+>**>>)[]=  *#-  }
 ]}}}[[][}#@%#}[[)<<<][[##[]]]<<<<])<<>>)+ @@@@%- }
 [][[[[[[}>  *><=++-++++=+><<)<<)))]]])]][}#>--@@=-
 @@@@@@@@@%#@[])+ =>}#@@@%[]>=-    :+**>>)<<}% }@@@
 ==----:--=++**:@@@@[><<<)][#@#@@@@[@#[}[]]]))=[**+
 ><)<<)))))<)<**@@@    :*>>>*-@@@@* -*><>><>>)))<))
 ))<])))<)>+   +[}@@@@@* -<<>  <@@@@   =*><<<<<<<<)
 ><<<<)]<=-)@@@@}#}}#@@@@     @@[)]#@@@
 ]]]]])>:@@# @}@@@@@@@@@@@@@@@@%}[[[#@@@@@@@@@@@@@@@
 ]]<<>*>)% <@@@@@@@@}[)>-=#@@  @#}@@@@@]@@@@@@@@@}"#;

const FRAME_TWO: &str = r#" ]))])]])])[]]][]][[]]]#@> :-+@@  <#[]]]]]]]]]]]]]]
 ]]]]]])]]])]]]]]])]][@@   +>=->@]+[}}[]]]][]]]))]]
 ]]]]]]]]]]]]]]][]]]}@)  *<+    =<[}))[}[}))]]])))<
 ]]]]][}}[]]]))))))#@: @@@@#<@@@@}- ]))<>++<>><)))]
 )]]][[)][]<<*=+==)@  @@@@}#>@@@%@@%<<))#@@#}@}[@%[
 ][[}] - *]]]@@@@@@ -<=[)#@@@#<-[#}}[*)@+:]}#}}=  %
 ]][<*@@@@@@@@}>**                 =*)<:=}) [)%@@+
 }*+][@@}    *<]}*=*>>)]][[]))[])])<<))<]@:+%][[%%)
 #+*<)>*>@@@%}}}#@@[[]]<**+>>*>>>)][[[[[)]}}]][]][]
 [##<]#}}[[][}}[}})))>>>*<>>>>****>*++=+****>)])]))
 [[}}}][[[[[]*==-=+=  :-+>][}##}}]*=   :=<>)<<><)]]
 []]][[[[[[[[}#%%@#[@@@@@###}}}}}#)@@@@@]#}}[[]]]]]
 @@@@@@@@@@@@@@@@@@]@@@@#%@@@@%%%#>%#%@)>[####%}}}}
 ++===----:::::-::::@@@) :=-====== @@@@ +***++*****
 >><>)<)<<))<<<<<*+ #@@@- +<<<)))>+@@%@ =<<<)<<<<))
 <))))))))))<<+:  *][#%@@)  +<)<>- -@@@@  -*<)<))<<
 ))<<<<<)<<*: <@@@@#}[[]#@@@     +@@}]]%@@]
 >))]]]))<<}@@<@]]@@@@@@@@@@@@@@@@@}}[)>)%@@@@@@@@@]
 <<<>>*+*=#+  =@@@@@@@@@@@@@<)@@@>@}]}@@@@@#]#@@@@@]"#;

const FRAME_THREE: &str = r#" ]]]])]]])[]]][]]]]]][@@- =%[<=+<#@%}])]]]]]]]]]]]]
 ]]]]]]]]]]]]]])]]]]]%#::+-=><>++=+]}%]]]]]]]]]]]]]
 ]]]]]]]]]]]]]]]]]][@@-:+>++><]]>    %%@%%}}}[[[]])
 ]]])]]]]]]]]]]]]][%#: :=+**<>*)}<@@#}>*>]@}}#[))]]
 ]]]]]]]]]]]]]]][[@%  =]>**:   >))+-==        :<)])
 ]]]]]]]]]]])]])}%<  @[#})- )@@#[]=-*]%@@@@}[]>)<<]
 ]]]]]]]]])]]]][@< @@@@%}[[@@@@[}[%}<+=+]}%@@}#}[]]
 ])[)]]]])<>*+*#}  @@@]][})<]@)<[]}#@@#]<>]#}#}}[}#
 ]])]])<>>)[@@@@ ++]#)}%%%}}])]]}}]]<]#####[]}}@@}]
 *#[])][#@@@@@] +>>=+==*><><<>-  :-**<<)<<)[[}<*-*>
 -)#}[[@@@><[+  : :            : -=*=>>][[]])<)]]][
 : #}<><}<[}>---+*+*>>>>><)))]))<))<<<<)*><<]]<[[]]
 }<[]+= =)})*--=**>><>*>>>*>*>>>>><))<))<<><><><<))
 [))<><}[[}[>*+><**>>>>>**+*>>><<<<))))><>><*>*>>><
 }#[[]}[}#[}[]<>>*>*+*<<<<)<)<<>>**>++**>+*+***+>)<
 ][][}[[[[>*>>*+-     =+<)))])[]]]])>= :  -=><]]]]]
 ][[####}]##%%%##@@@@@@@@@@@@@@@@@@#]@@@@@@@%%@@@##
 @@%##[##%##}})}@@@@@@->>>>*>*>>>>><)##%%@<=<)*>>>>
 -=========+++=]@@%%%  >>>><>>>>>>>-}}%%%@ +<><<<<<
 <<<)))<)<<<<<>=@@@%@+-=*><<<<)))<<<@@@%%@ =)<<><<<
 )])]))<<)<*-    <%@@@@ ::+><<<<)<>+<@@%#@] -*<<)<)
 )<<<<><-  -@@@@@[<)#[@@@@< *<<))>+   @@@@@@*: -*>>
 ))<)>=-*@@@@}]]}%###}#%@@@)  --: +@@@#))))}@@@@
 ))>*+@@@%%[]]#%@@@@@@@@@@%@@@%}%@@@#}}}[[])[#}@@@@)
 >*+%@@)  @#%@@@@@@%%@@@@@@@@@@@@@@@#}}}[##%@@@@@@@>
 >*<%<  <@@@@@@@@@@@@}}])>=:*)@@@@->@#[]}%@@@@@)+*}+"#;

const FRAMES: [&str; 3] = [
    FRAME_ONE,
    FRAME_TWO,
    FRAME_THREE,
];


// ============================================================
// ANIMATION STATISTICS
// ============================================================

struct Statistics {
    current_frame: usize,
    frames_played: u64,
    start_time: Option<Instant>,
}

impl Statistics {
    fn new() -> Self {
        Self {
            current_frame: 0,
            frames_played: 0,
            start_time: None,
        }
    }

    fn runtime(&self) -> Duration {
        self.start_time
            .map(|start| start.elapsed())
            .unwrap_or(Duration::ZERO)
    }

    fn average_fps(&self) -> f64 {
        let seconds = self.runtime().as_secs_f64();

        if seconds <= 0.0 {
            return 0.0;
        }

        self.frames_played as f64 / seconds
    }
}


// ============================================================
// TERMINAL UTILITIES
// ============================================================

struct Terminal;

impl Terminal {
    fn clear() {
        print!("\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
    }

    fn home() {
        print!("\x1b[H");
        let _ = io::stdout().flush();
    }

    fn hide_cursor(config: &Config) {
        if config.hide_cursor {
            print!("\x1b[?25l");
            let _ = io::stdout().flush();
        }
    }

    fn show_cursor() {
        print!("\x1b[?25h");
        let _ = io::stdout().flush();
    }

    fn reset() {
        print!("{}", colors::RESET);
        let _ = io::stdout().flush();
    }

    fn is_tty() -> bool {
        io::stdout().is_terminal()
    }

    fn dimensions() -> (usize, usize) {
        // Portable fallback dimensions.
        // A terminal-specific library could provide exact values.
        (80, 24)
    }
}


// ============================================================
// LOGGING SYSTEM
// ============================================================

struct Logger;

impl Logger {
    fn info(config: &Config, message: &str) {
        if config.debug {
            println!("[INFO] {}", message);
        }
    }

    fn warning(message: &str) {
        eprintln!("[WARNING] {}", message);
    }

    fn error(message: &str) {
        eprintln!("[ERROR] {}", message);
    }

    fn success(message: &str) {
        println!("[SUCCESS] {}", message);
    }
}


// ============================================================
// FRAME MANAGER
// ============================================================

struct FrameManager;

impl FrameManager {
    fn get_frame(index: usize) -> &'static str {
        FRAMES[index]
    }

    fn get_next(index: usize, config: &Config) -> usize {
        let count = FRAMES.len();

        if config.reverse {
            (index + count - 1) % count
        } else {
            (index + 1) % count
        }
    }

    fn get_count() -> usize {
        FRAMES.len()
    }

    fn dimensions(frame: &str) -> (usize, usize) {
        let lines: Vec<&str> = frame.lines().collect();

        let width = lines
            .iter()
            .map(|line| line.len())
            .max()
            .unwrap_or(0);

        (width, lines.len())
    }

    fn largest_dimensions() -> (usize, usize) {
        let dimensions: Vec<(usize, usize)> = FRAMES
            .iter()
            .map(|frame| Self::dimensions(frame))
            .collect();

        let width = dimensions
            .iter()
            .map(|d| d.0)
            .max()
            .unwrap_or(0);

        let height = dimensions
            .iter()
            .map(|d| d.1)
            .max()
            .unwrap_or(0);

        (width, height)
    }
}


// ============================================================
// DISPLAY MANAGER
// ============================================================

struct Display;

impl Display {
    fn render(frame: &str, index: usize, config: &Config) {
        Terminal::home();

        print!("{}", frame);
        print!("\x1b[J");

        if config.show_frame_counter {
            print!(
                "\n\nFrame: {}/{}",
                index + 1,
                FRAMES.len()
            );
        }

        if config.show_information {
            print!(
                "\nBata {} | {} FPS",
                APP_VERSION,
                config.fps
            );
        }

        let _ = io::stdout().flush();
    }

    fn startup() {
        println!("{} v{}", APP_NAME, APP_VERSION);
    }
}


// ============================================================
// TIMING SYSTEM
// ============================================================

struct Timer;

impl Timer {
    fn delay(config: &Config) -> Duration {
        Duration::from_secs_f64(1.0 / config.fps)
    }

    fn wait(config: &Config) {
        thread::sleep(Self::delay(config));
    }
}


// ============================================================
// ANIMATION ENGINE
// ============================================================

struct AnimationEngine {
    running: bool,
    frame_index: usize,
    statistics: Statistics,
}

impl AnimationEngine {
    fn new() -> Self {
        Self {
            running: false,
            frame_index: 0,
            statistics: Statistics::new(),
        }
    }

    fn start(&mut self, config: &Config) {
        if self.running {
            return;
        }

        self.running = true;
        self.statistics.start_time = Some(Instant::now());

        if config.clear_on_start {
            Terminal::clear();
        }

        Terminal::hide_cursor(config);

        Logger::info(config, "Animation started.");

        while self.running {
            let frame = FrameManager::get_frame(self.frame_index);

            Display::render(frame, self.frame_index, config);

            self.statistics.current_frame = self.frame_index;
            self.statistics.frames_played += 1;

            self.frame_index =
                FrameManager::get_next(self.frame_index, config);

            Timer::wait(config);

            if !config.looping && self.frame_index == 0 {
                self.stop(config);
            }
        }
    }

    fn stop(&mut self, config: &Config) {
        self.running = false;
        Logger::info(config, "Animation stopped.");
    }

    fn reset(&mut self) {
        self.frame_index = 0;
        self.statistics = Statistics::new();
    }
}


// ============================================================
// DIAGNOSTICS
// ============================================================

struct Diagnostics;

impl Diagnostics {
    fn print(config: &Config) {
        let (width, height) = Terminal::dimensions();
        let (frame_width, frame_height) =
            FrameManager::largest_dimensions();

        println!("\n========== BATA DIAGNOSTICS ==========");

        println!("Application: {}", APP_NAME);
        println!("Version: {}", APP_VERSION);
        println!("Author: {}", APP_AUTHOR);
        println!("Runtime: Rust");
        println!("Platform: {}", env::consts::OS);
        println!("Architecture: {}", env::consts::ARCH);

        println!("Terminal width: {}", width);
        println!("Terminal height: {}", height);

        println!("Frames: {}", FrameManager::get_count());

        println!("Frame width: {}", frame_width);
        println!("Frame height: {}", frame_height);

        println!("Configured FPS: {}", config.fps);
        println!("TTY: {}", Terminal::is_tty());

        println!("======================================\n");
    }
}


// ============================================================
// COMMAND LINE INTERFACE
// ============================================================

struct CLI;

impl CLI {
    fn help() {
        println!(
            r#"
BATA - BATARONG
Version {version}

USAGE:
    bata [options]

OPTIONS:
    --help              Show this help menu
    --version           Show version
    --fps NUMBER        Set animation FPS
    --reverse           Reverse animation direction
    --info              Show application information
    --counter           Show frame counter
    --debug             Enable debug logging
    --diagnostics       Show system diagnostics
    --no-cursor-hide    Keep terminal cursor visible

EXAMPLES:
    bata
    bata --fps 10
    bata --reverse
    bata --fps 8 --counter
    bata --diagnostics
"#,
            version = APP_VERSION
        );
    }

    fn configure() -> Result<Option<Config>, String> {
        let mut config = Config::default();

        let args: Vec<String> = env::args().skip(1).collect();

        let mut index = 0;

        while index < args.len() {
            match args[index].as_str() {
                "--help" => {
                    Self::help();
                    return Ok(None);
                }

                "--version" => {
                    println!("{} v{}", APP_NAME, APP_VERSION);
                    return Ok(None);
                }

                "--fps" => {
                    index += 1;

                    if index >= args.len() {
                        return Err("--fps requires a number.".into());
                    }

                    let fps: f64 = args[index]
                        .parse()
                        .map_err(|_| "Invalid FPS value.")?;

                    if fps <= 0.0 || fps > 60.0 {
                        return Err(
                            "FPS must be greater than 0 and no more than 60."
                                .into()
                        );
                    }

                    config.fps = fps;
                }

                "--reverse" => {
                    config.reverse = true;
                }

                "--info" => {
                    config.show_information = true;
                }

                "--counter" => {
                    config.show_frame_counter = true;
                }

                "--debug" => {
                    config.debug = true;
                }

                "--no-cursor-hide" => {
                    config.hide_cursor = false;
                }

                "--diagnostics" => {
                    Diagnostics::print(&config);
                    return Ok(None);
                }

                unknown => {
                    return Err(format!(
                        "Unknown argument: {}",
                        unknown
                    ));
                }
            }

            index += 1;
        }

        Ok(Some(config))
    }
}


// ============================================================
// SHUTDOWN HANDLER
// ============================================================

struct Shutdown;

impl Shutdown {
    fn execute(config: &Config) {
        Terminal::reset();
        Terminal::show_cursor();

        if config.clear_on_exit {
            Terminal::clear();
        }

        println!();
    }
}


// ============================================================
// MAIN APPLICATION
// ============================================================

fn main() {
    let config = match CLI::configure() {
        Ok(Some(config)) => config,

        Ok(None) => return,

        Err(error) => {
            Logger::error(&error);
            process::exit(1);
        }
    };

    if !Terminal::is_tty() {
        Logger::error(
            "Bata requires an interactive terminal."
        );

        process::exit(1);
    }

    let mut engine = AnimationEngine::new();

    let result = std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| {
            engine.start(&config);
        })
    );

    engine.stop(&config);
    Shutdown::execute(&config);

    if result.is_err() {
        Logger::error("Bata encountered an unexpected error.");
        process::exit(1);
    }
}


// ============================================================
// ENTRY POINT
// ============================================================

fn entry_point() {
    main();
}

fn main_wrapper() {
    entry_point();
}


// ============================================================
// END OF BATA
// ============================================================
