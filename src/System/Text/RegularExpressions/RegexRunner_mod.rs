use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexRunner")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexRunner", feature = "System+Text+RegularExpressions+RegexRunner")]
    class RegexRunner: __il::Il2CppObject, contract = RegexRunner_Methods {
        fields {
            pub runtextbeg: i32,
            pub runtextend: i32,
            pub runtextstart: i32,
            pub runtext: __il::Gc<__il::Il2CppString>,
            pub runtextpos: i32,
            pub runtrack: __il::Gc<__il::Il2CppArray<i32>>,
            pub runtrackpos: i32,
            pub runstack: __il::Gc<__il::Il2CppArray<i32>>,
            pub runstackpos: i32,
            pub runcrawl: __il::Gc<__il::Il2CppArray<i32>>,
            pub runcrawlpos: i32,
            pub runtrackcount: i32,
            pub runmatch: __il::Gc<crate::System::Text::RegularExpressions::Match>,
            pub runregex: __il::Gc<crate::System::Text::RegularExpressions::Regex>,
            pub _timeout: i32,
            pub _ignoreTimeout: bool,
            pub _timeoutOccursAt: i32,
            pub _timeoutChecksToSkip: i32,
        }
        consts {
            TimeoutCheckFrequency: i32 = 1000i32;
        }
        methods {
            inst fn Capture(capnum: i32, start: i32, end: i32);
            inst fn CheckTimeout();
            inst fn Crawl(i: i32);
            inst fn Crawlpos() -> i32;
            inst fn DoCheckTimeout();
            inst fn DoubleCrawl();
            inst fn DoubleStack();
            inst fn DoubleTrack();
            inst fn EnsureStorage();
            abstract(5) fn FindFirstChar() -> bool;
            abstract(4) fn Go();
            inst fn InitMatch();
            abstract(6) fn InitTrackCount();
            inst fn IsBoundary(index: i32, startpos: i32, endpos: i32) -> bool;
            inst fn IsECMABoundary(index: i32, startpos: i32, endpos: i32) -> bool;
            inst fn IsMatched(cap: i32) -> bool;
            inst fn MatchIndex(cap: i32) -> i32;
            inst fn MatchLength(cap: i32) -> i32;
            ctor fn New();
            inst fn Popcrawl() -> i32;
            inst fn Scan(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, text: __il::Gc<__il::Il2CppString>, textbeg: i32, textend: i32, textstart: i32, prevlen: i32, quick: bool, timeout: crate::System::TimeSpan) -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            inst fn StartTimeoutWatch();
            inst fn TidyMatch(quick: bool) -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            inst fn TransferCapture(capnum: i32, uncapnum: i32, start: i32, end: i32);
            inst fn Uncapture();
            inst fn _ctor() = ".ctor";
        }
    }
}
