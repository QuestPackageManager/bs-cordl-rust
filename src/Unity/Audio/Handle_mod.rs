use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Audio+Handle")]
cordl_type! {
    #[il2cpp("Unity.Audio", "Handle", feature = "Unity+Audio+Handle")]
    struct Handle {
        implements {
            crate::System::IEquatable_1<crate::Unity::Audio::Handle>,
        }
        fields {
            pub m_Node: crate::System::IntPtr,
            pub Version: i32,
        }
        types {
            #[cfg(feature = "Unity+Audio+Handle+Node")]
            pub Node = crate::Unity::Audio::Handle_Node;
        }
        methods {
            inst fn CheckValidOrThrow();
            inst fn Equals_Handle0(other: crate::Unity::Audio::Handle) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_AtomicNode() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Valid() -> bool;
            inst fn get_ValidAndNotDisposed() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Audio+Handle+Node")]
cordl_type! {
    #[il2cpp("Unity.Audio", "Handle/Node", feature = "Unity+Audio+Handle+Node")]
    struct Handle_Node {
        fields {
            pub Next: __il::Gc<__il::Il2CppObject>,
            pub Id: i32,
            pub Version: i32,
            pub AllocationFlags: i32,
        }
    }
}
