use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+VariantCheckpoint")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "VariantCheckpoint", feature = "Meta+XR+BuildingBlocks+VariantCheckpoint")]
    class VariantCheckpoint: __il::Il2CppObject {
        fields {
            pub _memberName: __il::Gc<__il::Il2CppString>,
            pub _value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(memberName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(memberName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_MemberName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
