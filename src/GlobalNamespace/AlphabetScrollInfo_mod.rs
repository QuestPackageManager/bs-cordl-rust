use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlphabetScrollInfo")]
cordl_type! {
    #[il2cpp("", "AlphabetScrollInfo", feature = "AlphabetScrollInfo")]
    class AlphabetScrollInfo: __il::Il2CppObject {
        types {
            #[cfg(feature = "AlphabetScrollInfo+Data")]
            pub Data = crate::GlobalNamespace::AlphabetScrollInfo_Data;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AlphabetScrollInfo+Data")]
cordl_type! {
    #[il2cpp("", "AlphabetScrollInfo/Data", feature = "AlphabetScrollInfo+Data")]
    class AlphabetScrollInfo_Data: __il::Il2CppObject {
        fields {
            pub character: __il::Il2CppChar,
            pub cellIdx: i32,
        }
        methods {
            ctor fn New(character: __il::Il2CppChar, cellIdx: i32);
            inst fn _ctor(character: __il::Il2CppChar, cellIdx: i32) = ".ctor";
        }
    }
}
