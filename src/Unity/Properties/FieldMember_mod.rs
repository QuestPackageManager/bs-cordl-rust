use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+FieldMember")]
cordl_type! {
    #[il2cpp("Unity.Properties", "FieldMember", feature = "Unity+Properties+FieldMember")]
    struct FieldMember {
        implements {
            crate::Unity::Properties::IMemberInfo,
        }
        fields {
            pub m_FieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetCustomAttributes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>>;
            inst fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn SetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>) = ".ctor";
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
