use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+BlittableArrayWrapper")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "BlittableArrayWrapper", feature = "UnityEngine+Bindings+BlittableArrayWrapper")]
    struct BlittableArrayWrapper {
        fields {
            pub data: __il::Gc<__il::Il2CppObject>,
            pub _cordl_size: i32,
            pub updateFlags: crate::UnityEngine::Bindings::BlittableArrayWrapper_UpdateFlags,
        }
        types {
            #[cfg(feature = "UnityEngine+Bindings+BlittableArrayWrapper+UpdateFlags")]
            pub UpdateFlags = crate::UnityEngine::Bindings::BlittableArrayWrapper_UpdateFlags;
        }
        methods {
            inst fn Unmarshal<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>);
            inst fn _ctor(data: __il::Gc<__il::Il2CppObject>, _cordl_size: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Bindings+BlittableArrayWrapper+UpdateFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "BlittableArrayWrapper/UpdateFlags")]
    enum BlittableArrayWrapper_UpdateFlags: i32 {
        DataIsEmpty = 4i32,
        DataIsNativeOwnedMemory = 3i32,
        DataIsNativePointer = 2i32,
        DataIsNull = 5i32,
        NoUpdateNeeded = 0i32,
        SizeChanged = 1i32,
    }
}
