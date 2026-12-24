use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TermInfoDriver")]
cordl_type! {
    #[il2cpp("System", "TermInfoDriver", feature = "System+TermInfoDriver")]
    class TermInfoDriver: __il::Il2CppObject {
        implements {
            crate::System::IConsoleDriver,
        }
        fields {
            pub reader: __il::Gc<crate::System::TermInfoReader>,
            pub cursorLeft: i32,
            pub cursorTop: i32,
            pub title: __il::Gc<__il::Il2CppString>,
            pub titleFormat: __il::Gc<__il::Il2CppString>,
            pub cursorVisible: bool,
            pub csrVisible: __il::Gc<__il::Il2CppString>,
            pub csrInvisible: __il::Gc<__il::Il2CppString>,
            pub clear: __il::Gc<__il::Il2CppString>,
            pub bell: __il::Gc<__il::Il2CppString>,
            pub term: __il::Gc<__il::Il2CppString>,
            pub stdin: __il::Gc<crate::System::IO::StreamReader>,
            pub stdout: __il::Gc<crate::System::IO::CStreamWriter>,
            pub windowWidth: i32,
            pub windowHeight: i32,
            pub bufferHeight: i32,
            pub bufferWidth: i32,
            pub buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub readpos: i32,
            pub writepos: i32,
            pub keypadXmit: __il::Gc<__il::Il2CppString>,
            pub keypadLocal: __il::Gc<__il::Il2CppString>,
            pub inited: bool,
            pub initLock: __il::Gc<__il::Il2CppObject>,
            pub initKeys: bool,
            pub origPair: __il::Gc<__il::Il2CppString>,
            pub origColors: __il::Gc<__il::Il2CppString>,
            pub cursorAddress: __il::Gc<__il::Il2CppString>,
            pub fgcolor: crate::System::ConsoleColor,
            pub setfgcolor: __il::Gc<__il::Il2CppString>,
            pub setbgcolor: __il::Gc<__il::Il2CppString>,
            pub maxColors: i32,
            pub noGetPosition: bool,
            pub keymap: __il::Gc<crate::System::Collections::Hashtable>,
            pub rootmap: __il::Gc<crate::System::ByteMatcher>,
            pub rl_startx: i32,
            pub rl_starty: i32,
            pub control_characters: __il::Gc<__il::Il2CppArray<u8>>,
            pub echobuf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub echon: i32,
        }
        methods {
            inst fn AddStringMapping(s: crate::System::TermInfoStrings);
            inst fn AddToBuffer(b: i32);
            inst fn AdjustBuffer();
            inst fn CheckWindowDimensions();
            inst fn CreateKeyInfoFromInt(n: i32, alt: bool) -> crate::System::ConsoleKeyInfo;
            inst fn CreateKeyMap();
            inst fn Echo(key: crate::System::ConsoleKeyInfo);
            inst fn EchoFlush();
            inst fn GetCursorPosition();
            inst fn GetKeyFromBuffer(cooked: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn IncrementX();
            inst fn Init();
            inst fn InitKeys();
            inst fn InputPending() -> bool;
            inst fn IsSpecialKey_ConsoleKeyInfo0(key: crate::System::ConsoleKeyInfo) -> bool = "IsSpecialKey";
            inst fn IsSpecialKey_Il2CppChar1(c: __il::Il2CppChar) -> bool = "IsSpecialKey";
            ctor fn New(term: __il::Gc<__il::Il2CppString>);
            inst fn QueueEcho(c: __il::Il2CppChar);
            inst fn Read(dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            inst fn ReadKey(intercept: bool) -> crate::System::ConsoleKeyInfo;
            inst fn ReadKeyInternal(fresh: __il::ByRefMut<bool>) -> crate::System::ConsoleKeyInfo;
            inst fn ReadLine() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadToEnd() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadUntilConditionInternal(haltOnNewLine: bool) -> __il::Gc<__il::Il2CppString>;
            static fn SearchTerminfo(term: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn SetCursorPosition(left: i32, top: i32);
            static fn TryTermInfoDir(dir: __il::Gc<__il::Il2CppString>, term: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn WriteConsole(str: __il::Gc<__il::Il2CppString>);
            inst fn WriteSpecialKey_ConsoleKeyInfo0(key: crate::System::ConsoleKeyInfo) = "WriteSpecialKey";
            inst fn WriteSpecialKey_Il2CppChar1(c: __il::Il2CppChar) = "WriteSpecialKey";
            inst fn _ctor(term: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Initialized() -> bool;
            inst fn get_WindowHeight() -> i32;
            inst fn get_WindowWidth() -> i32;
        }
    }
}
