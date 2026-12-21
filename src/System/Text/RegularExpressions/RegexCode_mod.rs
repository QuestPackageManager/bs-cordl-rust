use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexCode")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexCode", feature = "System+Text+RegularExpressions+RegexCode")]
    class RegexCode: __il::Il2CppObject {
        fields {
            pub Codes: __il::Gc<__il::Il2CppArray<i32>>,
            pub Strings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub TrackCount: i32,
            pub Caps: __il::Gc<crate::System::Collections::Hashtable>,
            pub CapSize: i32,
            pub FCPrefix: crate::System::Nullable_1<crate::System::Text::RegularExpressions::RegexPrefix>,
            pub BMPrefix: __il::Gc<crate::System::Text::RegularExpressions::RegexBoyerMoore>,
            pub Anchors: i32,
            pub RightToLeft: bool,
        }
        consts {
            Back: i32 = 128i32;
            Back2: i32 = 256i32;
            Backjump: i32 = 35i32;
            Beginning: i32 = 18i32;
            Bol: i32 = 14i32;
            Boundary: i32 = 16i32;
            Branchcount: i32 = 28i32;
            Branchmark: i32 = 24i32;
            Capturemark: i32 = 32i32;
            Ci: i32 = 512i32;
            ECMABoundary: i32 = 41i32;
            End: i32 = 21i32;
            EndZ: i32 = 20i32;
            Eol: i32 = 15i32;
            Forejump: i32 = 36i32;
            Getmark: i32 = 33i32;
            Goto: i32 = 38i32;
            Lazybranch: i32 = 23i32;
            Lazybranchcount: i32 = 29i32;
            Lazybranchmark: i32 = 25i32;
            Mask: i32 = 63i32;
            Multi: i32 = 12i32;
            NonECMABoundary: i32 = 42i32;
            Nonboundary: i32 = 17i32;
            Nothing: i32 = 22i32;
            Notone: i32 = 10i32;
            Notonelazy: i32 = 7i32;
            Notoneloop: i32 = 4i32;
            Notonerep: i32 = 1i32;
            Nullcount: i32 = 26i32;
            Nullmark: i32 = 30i32;
            One: i32 = 9i32;
            Onelazy: i32 = 6i32;
            Oneloop: i32 = 3i32;
            Onerep: i32 = 0i32;
            Prune: i32 = 39i32;
            Ref: i32 = 13i32;
            Rtl: i32 = 64i32;
            Set: i32 = 11i32;
            Setcount: i32 = 27i32;
            Setjump: i32 = 34i32;
            Setlazy: i32 = 8i32;
            Setloop: i32 = 5i32;
            Setmark: i32 = 31i32;
            Setrep: i32 = 2i32;
            Start: i32 = 19i32;
            Stop: i32 = 40i32;
            Testref: i32 = 37i32;
        }
        methods {
            ctor fn New(codes: __il::Gc<__il::Il2CppArray<i32>>, stringlist: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, trackcount: i32, caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, bmPrefix: __il::Gc<crate::System::Text::RegularExpressions::RegexBoyerMoore>, fcPrefix: crate::System::Nullable_1<crate::System::Text::RegularExpressions::RegexPrefix>, anchors: i32, rightToLeft: bool);
            static fn OpcodeBacktracks(Op: i32) -> bool;
            inst fn _ctor(codes: __il::Gc<__il::Il2CppArray<i32>>, stringlist: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, trackcount: i32, caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, bmPrefix: __il::Gc<crate::System::Text::RegularExpressions::RegexBoyerMoore>, fcPrefix: crate::System::Nullable_1<crate::System::Text::RegularExpressions::RegexPrefix>, anchors: i32, rightToLeft: bool) = ".ctor";
        }
    }
}
