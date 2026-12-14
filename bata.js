
#!/usr/bin/env node

'use strict';

/*
============================================================
                    BATA - BATARONG
============================================================

Version: 2.0
Language: JavaScript (Node.js)

Description:
Batarong is everyone's favorite dancing triangle.
No one knows who truly made it.
But it is still roaming the world.

============================================================
*/

// ==========================================================
// IMPORTS
// ==========================================================

const process = require('process');

// ==========================================================
// APPLICATION INFORMATION
// ==========================================================

const APPLICATION = {
    name: 'Bata',
    fullName: 'Batarong',
    version: '2.0',
    author: 'AT6-Git',
    language: 'JavaScript',
    runtime: 'Node.js',
    description: 'A mysterious dancing ASCII triangle.'
};

// ==========================================================
// CONFIGURATION
// ==========================================================

const CONFIG = {

    // Animation speed
    fps: 4,

    // Terminal settings
    hideCursor: true,
    clearOnStart: true,
    clearOnExit: false,

    // Animation settings
    loop: true,
    reverse: false,

    // Display settings
    showInformation: false,
    showFrameCounter: false,
    showVersion: false,

    // Performance settings
    usePreciseTiming: true,

    // Debug settings
    debug: false

};

// ==========================================================
// TERMINAL COLORS
// ==========================================================

const COLORS = {

    reset: '\x1b[0m',

    black: '\x1b[30m',
    red: '\x1b[31m',
    green: '\x1b[32m',
    yellow: '\x1b[33m',
    blue: '\x1b[34m',
    magenta: '\x1b[35m',
    cyan: '\x1b[36m',
    white: '\x1b[37m',

    brightBlack: '\x1b[90m',
    brightRed: '\x1b[91m',
    brightGreen: '\x1b[92m',
    brightYellow: '\x1b[93m',
    brightBlue: '\x1b[94m',
    brightMagenta: '\x1b[95m',
    brightCyan: '\x1b[96m',
    brightWhite: '\x1b[97m'

};

// ==========================================================
// ANIMATION FRAMES
// ==========================================================

const FRAME_ONE = String.raw` ]]])]]]]]])]]]])]]]])]}@@  >))[[]])]]]][]]]][]])))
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
 ]]<<>*>)% <@@@@@@@@}[)>-=#@@  @#}@@@@@]@@@@@@@@@}`;

const FRAME_TWO = String.raw` ]))])]])])[]]][]][[]]]#@> :-+@@  <#[]]]]]]]]]]]]]]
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
 <<<>>*+*=#+  =@@@@@@@@@@@@@<)@@@>@}]}@@@@@#]#@@@@@]`;

const FRAME_THREE = String.raw` ]]]])]]])[]]][]]]]]][@@- =%[<=+<#@%}])]]]]]]]]]]]]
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
 >*<%<  <@@@@@@@@@@@@}}])>=:*)@@@@->@#[]}%@@@@@)+*}+`;

const FRAMES = [
    FRAME_ONE,
    FRAME_TWO,
    FRAME_THREE
];

// ==========================================================
// ANIMATION STATISTICS
// ==========================================================

const STATISTICS = {

    totalFrames: FRAMES.length,

    currentFrame: 0,

    framesPlayed: 0,

    startTime: null,

    getRuntime() {

        if (!this.startTime) {
            return 0;
        }

        return Date.now() - this.startTime;

    },

    getAverageFPS() {

        const runtime = this.getRuntime();

        if (runtime === 0) {
            return 0;
        }

        return this.framesPlayed / (runtime / 1000);

    }

};

// ==========================================================
// TERMINAL UTILITIES
// ==========================================================

const Terminal = {

    clear() {

        process.stdout.write('\x1b[2J\x1b[H');

    },

    home() {

        process.stdout.write('\x1b[H');

    },

    hideCursor() {

        if (CONFIG.hideCursor) {
            process.stdout.write('\x1b[?25l');
        }

    },

    showCursor() {

        process.stdout.write('\x1b[?25h');

    },

    reset() {

        process.stdout.write(COLORS.reset);

    },

    getWidth() {

        return process.stdout.columns || 80;

    },

    getHeight() {

        return process.stdout.rows || 24;

    },

    getDimensions() {

        return {

            width: this.getWidth(),

            height: this.getHeight()

        };

    },

    isTTY() {

        return Boolean(process.stdout.isTTY);

    }

};

// ==========================================================
// LOGGING SYSTEM
// ==========================================================

const Logger = {

    info(message) {

        if (CONFIG.debug) {
            console.log(`[INFO] ${message}`);
        }

    },

    warning(message) {

        console.warn(`[WARNING] ${message}`);

    },

    error(message) {

        console.error(`[ERROR] ${message}`);

    },

    success(message) {

        console.log(`[SUCCESS] ${message}`);

    }

};

// ==========================================================
// FRAME MANAGER
// ==========================================================

const FrameManager = {

    getFrame(index) {

        return FRAMES[index];

    },

    getNext(index) {

        if (CONFIG.reverse) {

            return (index - 1 + FRAMES.length) % FRAMES.length;

        }

        return (index + 1) % FRAMES.length;

    },

    getCount() {

        return FRAMES.length;

    },

    getDimensions(frame) {

        const lines = frame.split('\n');

        return {

            width: Math.max(...lines.map(line => line.length)),

            height: lines.length

        };

    },

    getLargestDimensions() {

        const dimensions = FRAMES.map(frame =>
            this.getDimensions(frame)
        );

        return {

            width: Math.max(...dimensions.map(d => d.width)),

            height: Math.max(...dimensions.map(d => d.height))

        };

    }

};

// ==========================================================
// DISPLAY MANAGER
// ==========================================================

const Display = {

    render(frame, index) {

        Terminal.home();

        process.stdout.write(frame);

        process.stdout.write('\x1b[J');

        if (CONFIG.showFrameCounter) {

            process.stdout.write(
                `\n\nFrame: ${index + 1}/${FRAMES.length}`
            );

        }

        if (CONFIG.showInformation) {

            process.stdout.write(
                `\nBata ${APPLICATION.version} | ${CONFIG.fps} FPS`
            );

        }

        process.stdout.flush?.();

    },

    showStartup() {

        if (CONFIG.showVersion) {

            console.log(
                `${APPLICATION.name} v${APPLICATION.version}`
            );

        }

    }

};

// ==========================================================
// TIMING SYSTEM
// ==========================================================

const Timer = {

    getDelay() {

        return 1000 / CONFIG.fps;

    },

    sleep(milliseconds) {

        return new Promise(resolve => {

            setTimeout(resolve, milliseconds);

        });

    },

    async wait() {

        await this.sleep(this.getDelay());

    }

};

// ==========================================================
// ANIMATION ENGINE
// ==========================================================

const AnimationEngine = {

    running: false,

    frameIndex: 0,

    async start() {

        if (this.running) {
            return;
        }

        this.running = true;

        STATISTICS.startTime = Date.now();

        Terminal.clear();

        Terminal.hideCursor();

        Display.showStartup();

        Logger.info('Animation started.');

        while (this.running) {

            const frame = FrameManager.getFrame(this.frameIndex);

            Display.render(frame, this.frameIndex);

            STATISTICS.currentFrame = this.frameIndex;

            STATISTICS.framesPlayed++;

            this.frameIndex = FrameManager.getNext(this.frameIndex);

            await Timer.wait();

            if (!CONFIG.loop && this.frameIndex === 0) {

                this.stop();

            }

        }

    },

    stop() {

        this.running = false;

        Logger.info('Animation stopped.');

    },

    reset() {

        this.frameIndex = 0;

        STATISTICS.currentFrame = 0;

        STATISTICS.framesPlayed = 0;

        STATISTICS.startTime = null;

    }

};

// ==========================================================
// DIAGNOSTICS
// ==========================================================

const Diagnostics = {

    print() {

        const dimensions = Terminal.getDimensions();

        const frameDimensions = FrameManager.getLargestDimensions();

        console.log('\n========== BATA DIAGNOSTICS ==========');

        console.log(`Application: ${APPLICATION.name}`);

        console.log(`Version: ${APPLICATION.version}`);

        console.log(`Runtime: ${process.version}`);

        console.log(`Platform: ${process.platform}`);

        console.log(`Architecture: ${process.arch}`);

        console.log(`Terminal width: ${dimensions.width}`);

        console.log(`Terminal height: ${dimensions.height}`);

        console.log(`Frames: ${FRAMES.length}`);

        console.log(`Frame width: ${frameDimensions.width}`);

        console.log(`Frame height: ${frameDimensions.height}`);

        console.log(`Configured FPS: ${CONFIG.fps}`);

        console.log(`TTY: ${Terminal.isTTY()}`);

        console.log('======================================\n');

    }

};

// ==========================================================
// COMMAND LINE INTERFACE
// ==========================================================

const CLI = {

    arguments: process.argv.slice(2),

    has(argument) {

        return this.arguments.includes(argument);

    },

    getValue(argument, fallback) {

        const index = this.arguments.indexOf(argument);

        if (index === -1) {
            return fallback;
        }

        return this.arguments[index + 1] ?? fallback;

    },

    configure() {

        const fps = Number(this.getValue('--fps', CONFIG.fps));

        if (Number.isFinite(fps) && fps > 0 && fps <= 60) {

            CONFIG.fps = fps;

        }

        if (this.has('--reverse')) {

            CONFIG.reverse = true;

        }

        if (this.has('--info')) {

            CONFIG.showInformation = true;

        }

        if (this.has('--counter')) {

            CONFIG.showFrameCounter = true;

        }

        if (this.has('--debug')) {

            CONFIG.debug = true;

        }

        if (this.has('--no-cursor-hide')) {

            CONFIG.hideCursor = false;

        }

    },

    help() {

        console.log(`
BATA - BATARONG
Version ${APPLICATION.version}

USAGE:
    node bata.js [options]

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
    node bata.js
    node bata.js --fps 10
    node bata.js --reverse
    node bata.js --fps 8 --counter
    node bata.js --diagnostics

`);

    }

};

// ==========================================================
// SHUTDOWN HANDLER
// ==========================================================

const Shutdown = {

    executed: false,

    execute() {

        if (this.executed) {
            return;
        }

        this.executed = true;

        AnimationEngine.stop();

        Terminal.reset();

        Terminal.showCursor();

        if (CONFIG.clearOnExit) {

            Terminal.clear();

        }

        process.stdout.write('\n');

    }

};

// ==========================================================
// SIGNAL HANDLERS
// ==========================================================

process.on('SIGINT', () => {

    Shutdown.execute();

    process.exit(0);

});

process.on('SIGTERM', () => {

    Shutdown.execute();

    process.exit(0);

});

process.on('uncaughtException', error => {

    Shutdown.execute();

    Logger.error(error.stack || error.message);

    process.exit(1);

});

// ==========================================================
// MAIN APPLICATION
// ==========================================================

async function main() {

    CLI.configure();

    if (CLI.has('--help')) {

        CLI.help();

        return;

    }

    if (CLI.has('--version')) {

        console.log(
            `${APPLICATION.name} v${APPLICATION.version}`
        );

        return;

    }

    if (CLI.has('--diagnostics')) {

        Diagnostics.print();

        return;

    }

    if (!Terminal.isTTY()) {

        Logger.error('Bata requires an interactive terminal.');

        process.exitCode = 1;

        return;

    }

    await AnimationEngine.start();

}

// ==========================================================
// ENTRY POINT
// ==========================================================

main().catch(error => {

    Shutdown.execute();

    Logger.error(error.stack || error.message);

    process.exitCode = 1;

});

// ==========================================================
// END OF BATA
// ==========================================================

