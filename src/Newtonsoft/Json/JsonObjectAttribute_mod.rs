use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonObjectAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonObjectAttribute", feature = "Newtonsoft+Json+JsonObjectAttribute")]
    class JsonObjectAttribute: crate::Newtonsoft::Json::JsonContainerAttribute {
        fields {
            pub _memberSerialization: crate::Newtonsoft::Json::MemberSerialization,
            pub _missingMemberHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::MissingMemberHandling>,
            pub _itemRequired: crate::System::Nullable_1<crate::Newtonsoft::Json::Required>,
            pub _itemNullValueHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString2(id: __il::Gc<__il::Il2CppString>);
            ctor fn New_MemberSerialization1(memberSerialization: crate::Newtonsoft::Json::MemberSerialization);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_MemberSerialization1(memberSerialization: crate::Newtonsoft::Json::MemberSerialization) = ".ctor";
            inst fn get_ItemNullValueHandling() -> crate::Newtonsoft::Json::NullValueHandling;
            inst fn get_ItemRequired() -> crate::Newtonsoft::Json::Required;
            inst fn get_MemberSerialization() -> crate::Newtonsoft::Json::MemberSerialization;
            inst fn get_MissingMemberHandling() -> crate::Newtonsoft::Json::MissingMemberHandling;
            inst fn set_ItemNullValueHandling(value: crate::Newtonsoft::Json::NullValueHandling);
            inst fn set_ItemRequired(value: crate::Newtonsoft::Json::Required);
            inst fn set_MemberSerialization(value: crate::Newtonsoft::Json::MemberSerialization);
            inst fn set_MissingMemberHandling(value: crate::Newtonsoft::Json::MissingMemberHandling);
        }
    }
}
