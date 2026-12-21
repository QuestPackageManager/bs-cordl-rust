use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ReflectionValueProvider")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ReflectionValueProvider", feature = "Newtonsoft+Json+Serialization+ReflectionValueProvider")]
    class ReflectionValueProvider: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::IValueProvider,
        }
        fields {
            pub _memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>,
        }
        methods {
            inst fn GetValue(target: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn SetValue(target: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) = ".ctor";
        }
    }
}
