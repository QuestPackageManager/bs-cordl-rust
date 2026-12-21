use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SwapCollectionExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SwapCollectionExtensions", feature = "UnityEngine+Rendering+SwapCollectionExtensions")]
    class SwapCollectionExtensions: __il::Il2CppObject {
        methods {
            static fn TrySwap<TValue>(list: __il::Gc<crate::System::Collections::Generic::IList_1<TValue>>, from: i32, to: i32, error: __il::ByRefMut<__il::Gc<crate::System::Exception>>) -> bool;
        }
    }
}
