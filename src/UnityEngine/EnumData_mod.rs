use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EnumData")]
cordl_type! {
    #[il2cpp("UnityEngine", "EnumData", feature = "UnityEngine+EnumData")]
    struct EnumData {
        fields {
            pub values: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Enum>>>,
            pub flagValues: __il::Gc<__il::Il2CppArray<i32>>,
            pub displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub tooltip: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub flags: bool,
            pub underlyingType: __il::Gc<crate::System::Type>,
            pub _cordl_unsigned: bool,
            pub serializable: bool,
        }
    }
}
