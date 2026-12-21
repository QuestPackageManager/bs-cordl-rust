use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidGame")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidGame", feature = "UnityEngine+Android+AndroidGame")]
    class AndroidGame: __il::Il2CppObject {
        methods {
            static fn StopLoading(label: i32);
        }
    }
}
