use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSpace")]
cordl_type! {
    #[il2cpp("", "OVRSpace", feature = "OVRSpace")]
    struct OVRSpace {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRSpace>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        types {
            #[cfg(feature = "OVRSpace+StorageLocation")]
            pub StorageLocation = crate::GlobalNamespace::OVRSpace_StorageLocation;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRSpace0(other: crate::GlobalNamespace::OVRSpace) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetUuid(uuid: __il::ByRefMut<crate::System::Guid>) -> bool;
            inst fn _ctor(handle: u64) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_Valid() -> bool;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRSpace, rhs: crate::GlobalNamespace::OVRSpace) -> bool;
            static fn op_Implicit_OVRSpace1(space: crate::GlobalNamespace::OVRSpace) -> u64 = "op_Implicit";
            static fn op_Implicit_u64_0(handle: u64) -> crate::GlobalNamespace::OVRSpace = "op_Implicit";
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRSpace, rhs: crate::GlobalNamespace::OVRSpace) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpace+StorageLocation")]
cordl_type! {
    #[il2cpp("", "OVRSpace/StorageLocation")]
    enum OVRSpace_StorageLocation: i32 {
        Cloud = 1i32,
        Local = 0i32,
    }
}
