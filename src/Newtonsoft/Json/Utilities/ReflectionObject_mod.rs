use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ReflectionObject")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ReflectionObject", feature = "Newtonsoft+Json+Utilities+ReflectionObject")]
    class ReflectionObject: __il::Il2CppObject {
        fields {
            pub _Creator_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _Members_k__BackingField: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionMember>>>,
        }
        methods {
            static fn Create_Il2CppArray0(t: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionObject> = "Create";
            static fn Create_MethodBase_Il2CppArray1(t: __il::Gc<crate::System::Type>, creator: __il::Gc<crate::System::Reflection::MethodBase>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionObject> = "Create";
            inst fn GetType(member: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn GetValue(target: __il::Gc<__il::Il2CppObject>, member: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(creator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn SetValue(target: __il::Gc<__il::Il2CppObject>, member: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(creator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_Creator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionMember>>>;
        }
    }
}
