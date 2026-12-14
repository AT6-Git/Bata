
#!/usr/bin/env python3
# -*- coding: utf-8 -*-

"""
============================================================
                    BATA - BATARONG
============================================================

Version: 2.0
Language: Python 3

Description:
Batarong is everyone's favorite dancing triangle.
No one knows who truly made it.
But it is still roaming the world.

============================================================
"""

# ==========================================================
# IMPORTS
# ==========================================================

import sys
import os
import time
import signal
import platform
import shutil
import argparse
import traceback
from datetime import datetime


# ==========================================================
# APPLICATION INFORMATION
# ==========================================================

APPLICATION = {
    "name": "Bata",
    "full_name": "Batarong",
    "version": "2.0",
    "author": "AT6-Git",
    "language": "Python",
    "runtime": "Python 3",
    "description": "A mysterious dancing ASCII triangle."
}


# ==========================================================
# CONFIGURATION
# ==========================================================

CONFIG = {
    "fps": 4,

    "hide_cursor": True,
    "clear_on_start": True,
    "clear_on_exit": False,

    "loop": True,
    "reverse": False,

    "show_information": False,
    "show_frame_counter": False,
    "show_version": False,

    "use_precise_timing": True,

    "debug": False
}


# ==========================================================
# TERMINAL COLORS
# ==========================================================

class COLORS:

    RESET = "\033[0m"

    BLACK = "\033[30m"
    RED = "\033[31m"
    GREEN = "\033[32m"
    YELLOW = "\033[33m"
    BLUE = "\033[34m"
    MAGENTA = "\033[35m"
    CYAN = "\033[36m"
    WHITE = "\033[37m"

    BRIGHT_BLACK = "\033[90m"
    BRIGHT_RED = "\033[91m"
    BRIGHT_GREEN = "\033[92m"
    BRIGHT_YELLOW = "\033[93m"
    BRIGHT_BLUE = "\033[94m"
    BRIGHT_MAGENTA = "\033[95m"
    BRIGHT_CYAN = "\033[96m"
    BRIGHT_WHITE = "\033[97m"


# ==========================================================
# ANIMATION FRAMES
# ==========================================================

FRAME_ONE = r""" ]]])]]]]]])]]]])]]]])]}@@  >))[[]])]]]][]]]][]])))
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
 ]]<<>*>)% <@@@@@@@@}[)>-=#@@  @#}@@@@@]@@@@@@@@@}"""


FRAME_TWO = r""" ]))])]])])[]]][]][[]]]#@> :-+@@  <#[]]]]]]]]]]]]]]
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
 <<<>>*+*=#+  =@@@@@@@@@@@@@<)@@@>@}]}@@@@@#]#@@@@@]"""


FRAME_THREE = r""" ]]]])]]])[]]][]]]]]][@@- =%[<=+<#@%}])]]]]]]]]]]]]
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
 >*<%<  <@@@@@@@@@@@@}}])>=:*)@@@@->@#[]}%@@@@@)+*}+"""


FRAMES = [
    FRAME_ONE,
    FRAME_TWO,
    FRAME_THREE
]


# ==========================================================
# ANIMATION STATISTICS
# ==========================================================

class STATISTICS:

    total_frames = len(FRAMES)
    current_frame = 0
    frames_played = 0
    start_time = None

    @classmethod
    def get_runtime(cls):

        if cls.start_time is None:
            return 0

        return time.time() - cls.start_time

    @classmethod
    def get_average_fps(cls):

        runtime = cls.get_runtime()

        if runtime == 0:
            return 0

        return cls.frames_played / runtime


# ==========================================================
# TERMINAL UTILITIES
# ==========================================================

class Terminal:

    @staticmethod
    def clear():

        sys.stdout.write("\033[2J\033[H")
        sys.stdout.flush()

    @staticmethod
    def home():

        sys.stdout.write("\033[H")
        sys.stdout.flush()

    @staticmethod
    def hide_cursor():

        if CONFIG["hide_cursor"]:
            sys.stdout.write("\033[?25l")
            sys.stdout.flush()

    @staticmethod
    def show_cursor():

        sys.stdout.write("\033[?25h")
        sys.stdout.flush()

    @staticmethod
    def reset():

        sys.stdout.write(COLORS.RESET)
        sys.stdout.flush()

    @staticmethod
    def get_width():

        return shutil.get_terminal_size((80, 24)).columns

    @staticmethod
    def get_height():

        return shutil.get_terminal_size((80, 24)).lines

    @classmethod
    def get_dimensions(cls):

        return {
            "width": cls.get_width(),
            "height": cls.get_height()
        }

    @staticmethod
    def is_tty():

        return sys.stdout.isatty()


# ==========================================================
# LOGGING SYSTEM
# ==========================================================

class Logger:

    @staticmethod
    def info(message):

        if CONFIG["debug"]:
            print(f"[INFO] {message}")

    @staticmethod
    def warning(message):

        print(f"[WARNING] {message}", file=sys.stderr)

    @staticmethod
    def error(message):

        print(f"[ERROR] {message}", file=sys.stderr)

    @staticmethod
    def success(message):

        print(f"[SUCCESS] {message}")


# ==========================================================
# FRAME MANAGER
# ==========================================================

class FrameManager:

    @staticmethod
    def get_frame(index):

        return FRAMES[index]

    @staticmethod
    def get_next(index):

        if CONFIG["reverse"]:
            return (index - 1 + len(FRAMES)) % len(FRAMES)

        return (index + 1) % len(FRAMES)

    @staticmethod
    def get_count():

        return len(FRAMES)

    @staticmethod
    def get_dimensions(frame):

        lines = frame.split("\n")

        return {
            "width": max(len(line) for line in lines),
            "height": len(lines)
        }

    @classmethod
    def get_largest_dimensions(cls):

        dimensions = [
            cls.get_dimensions(frame)
            for frame in FRAMES
        ]

        return {
            "width": max(d["width"] for d in dimensions),
            "height": max(d["height"] for d in dimensions)
        }


# ==========================================================
# DISPLAY MANAGER
# ==========================================================

class Display:

    @staticmethod
    def render(frame, index):

        Terminal.home()

        sys.stdout.write(frame)
        sys.stdout.write("\033[J")

        if CONFIG["show_frame_counter"]:

            sys.stdout.write(
                f"\n\nFrame: {index + 1}/{len(FRAMES)}"
            )

        if CONFIG["show_information"]:

            sys.stdout.write(
                f"\nBata {APPLICATION['version']} | "
                f"{CONFIG['fps']} FPS"
            )

        sys.stdout.flush()

    @staticmethod
    def show_startup():

        if CONFIG["show_version"]:

            print(
                f"{APPLICATION['name']} "
                f"v{APPLICATION['version']}"
            )


# ==========================================================
# TIMING SYSTEM
# ==========================================================

class Timer:

    @staticmethod
    def get_delay():

        return 1.0 / CONFIG["fps"]

    @staticmethod
    def sleep(seconds):

        time.sleep(seconds)

    @classmethod
    def wait(cls):

        cls.sleep(cls.get_delay())


# ==========================================================
# ANIMATION ENGINE
# ==========================================================

class AnimationEngine:

    running = False
    frame_index = 0

    @classmethod
    def start(cls):

        if cls.running:
            return

        cls.running = True

        STATISTICS.start_time = time.time()

        if CONFIG["clear_on_start"]:
            Terminal.clear()

        Terminal.hide_cursor()

        Display.show_startup()

        Logger.info("Animation started.")

        try:

            while cls.running:

                frame = FrameManager.get_frame(cls.frame_index)

                Display.render(frame, cls.frame_index)

                STATISTICS.current_frame = cls.frame_index
                STATISTICS.frames_played += 1

                cls.frame_index = FrameManager.get_next(
                    cls.frame_index
                )

                Timer.wait()

                if not CONFIG["loop"] and cls.frame_index == 0:
                    cls.stop()

        finally:

            cls.stop()

    @classmethod
    def stop(cls):

        cls.running = False

        Logger.info("Animation stopped.")

    @classmethod
    def reset(cls):

        cls.frame_index = 0

        STATISTICS.current_frame = 0
        STATISTICS.frames_played = 0
        STATISTICS.start_time = None


# ==========================================================
# DIAGNOSTICS
# ==========================================================

class Diagnostics:

    @staticmethod
    def print():

        dimensions = Terminal.get_dimensions()

        frame_dimensions = FrameManager.get_largest_dimensions()

        print("\n========== BATA DIAGNOSTICS ==========")

        print(f"Application: {APPLICATION['name']}")
        print(f"Version: {APPLICATION['version']}")
        print(f"Runtime: {sys.version.split()[0]}")
        print(f"Platform: {platform.system()}")
        print(f"Architecture: {platform.machine()}")

        print(f"Terminal width: {dimensions['width']}")
        print(f"Terminal height: {dimensions['height']}")

        print(f"Frames: {len(FRAMES)}")

        print(f"Frame width: {frame_dimensions['width']}")
        print(f"Frame height: {frame_dimensions['height']}")

        print(f"Configured FPS: {CONFIG['fps']}")
        print(f"TTY: {Terminal.is_tty()}")

        print("======================================\n")


# ==========================================================
# COMMAND LINE INTERFACE
# ==========================================================

class CLI:

    @staticmethod
    def configure():

        parser = argparse.ArgumentParser(
            description="Bata - Batarong"
        )

        parser.add_argument(
            "--fps",
            type=float,
            default=CONFIG["fps"],
            help="Set animation FPS"
        )

        parser.add_argument(
            "--reverse",
            action="store_true",
            help="Reverse animation direction"
        )

        parser.add_argument(
            "--info",
            action="store_true",
            help="Show application information"
        )

        parser.add_argument(
            "--counter",
            action="store_true",
            help="Show frame counter"
        )

        parser.add_argument(
            "--debug",
            action="store_true",
            help="Enable debug logging"
        )

        parser.add_argument(
            "--no-cursor-hide",
            action="store_true",
            help="Keep terminal cursor visible"
        )

        parser.add_argument(
            "--diagnostics",
            action="store_true",
            help="Show system diagnostics"
        )

        parser.add_argument(
            "--version",
            action="version",
            version=f"{APPLICATION['name']} v{APPLICATION['version']}"
        )

        args = parser.parse_args()

        if 0 < args.fps <= 60:
            CONFIG["fps"] = args.fps
        else:
            parser.error("FPS must be greater than 0 and no more than 60.")

        CONFIG["reverse"] = args.reverse
        CONFIG["show_information"] = args.info
        CONFIG["show_frame_counter"] = args.counter
        CONFIG["debug"] = args.debug

        if args.no_cursor_hide:
            CONFIG["hide_cursor"] = False

        return args


# ==========================================================
# SHUTDOWN HANDLER
# ==========================================================

class Shutdown:

    executed = False

    @classmethod
    def execute(cls):

        if cls.executed:
            return

        cls.executed = True

        AnimationEngine.stop()

        Terminal.reset()
        Terminal.show_cursor()

        if CONFIG["clear_on_exit"]:
            Terminal.clear()

        sys.stdout.write("\n")
        sys.stdout.flush()


# ==========================================================
# SIGNAL HANDLERS
# ==========================================================

def handle_signal(signum, frame):

    Shutdown.execute()

    raise SystemExit(0)


signal.signal(signal.SIGINT, handle_signal)

if hasattr(signal, "SIGTERM"):
    signal.signal(signal.SIGTERM, handle_signal)


# ==========================================================
# MAIN APPLICATION
# ==========================================================

def main():

    args = CLI.configure()

    if args.diagnostics:

        Diagnostics.print()
        return

    if not Terminal.is_tty():

        Logger.error(
            "Bata requires an interactive terminal."
        )

        sys.exit(1)

    try:

        AnimationEngine.start()

    except KeyboardInterrupt:

        Shutdown.execute()

    except Exception as error:

        Shutdown.execute()

        Logger.error(
            traceback.format_exc()
        )

        sys.exit(1)

    finally:

        Shutdown.execute()


# ==========================================================
# ENTRY POINT
# ==========================================================

if __name__ == "__main__":

    try:

        main()

    except SystemExit:

        raise

    except Exception:

        Shutdown.execute()

        Logger.error(traceback.format_exc())

        sys.exit(1)


# ==========================================================
# END OF BATA
# ==========================================================
