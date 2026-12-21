use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyMember")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyMember", feature = "Unity+Properties+PropertyMember")]
    struct PropertyMember {
        implements {
            crate::Unity::Properties::IMemberInfo,
        }
        fields {
            pub m_PropertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetCustomAttributes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>>;
            inst fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn SetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) = ".ctor";
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
