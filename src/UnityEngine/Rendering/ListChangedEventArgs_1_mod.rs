use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ListChangedEventArgs_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ListChangedEventArgs`1", feature = "UnityEngine+Rendering+ListChangedEventArgs_1")]
    class ListChangedEventArgs_1<T>: crate::System::EventArgs {
        fields {
            pub index: i32,
            pub item: T,
        }
        methods {
            ctor fn New(index: i32, item: T);
            inst fn _ctor(index: i32, item: T) = ".ctor";
        }
    }
}
