use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+BlittableListWrapper")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "BlittableListWrapper", feature = "UnityEngine+Bindings+BlittableListWrapper")]
    struct BlittableListWrapper {
        fields {
            pub arrayWrapper: crate::UnityEngine::Bindings::BlittableArrayWrapper,
            pub listSize: i32,
        }
        methods {
            inst fn Unmarshal<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn _ctor(arrayWrapper: crate::UnityEngine::Bindings::BlittableArrayWrapper, listSize: i32) = ".ctor";
        }
    }
}
