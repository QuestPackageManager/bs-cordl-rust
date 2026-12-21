use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ReflectionAttributeProvider")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ReflectionAttributeProvider", feature = "Newtonsoft+Json+Serialization+ReflectionAttributeProvider")]
    class ReflectionAttributeProvider: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::IAttributeProvider,
        }
        fields {
            pub _attributeProvider: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn GetAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Attribute>>> = "GetAttributes";
            inst fn GetAttributes__cordl_bool0(inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Attribute>>> = "GetAttributes";
            ctor fn New(attributeProvider: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(attributeProvider: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
