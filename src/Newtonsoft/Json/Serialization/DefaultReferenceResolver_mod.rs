use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+DefaultReferenceResolver")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "DefaultReferenceResolver", feature = "Newtonsoft+Json+Serialization+DefaultReferenceResolver")]
    class DefaultReferenceResolver: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::IReferenceResolver,
        }
        fields {
            pub _referenceCount: i32,
        }
        methods {
            inst fn AddReference(context: __il::Gc<__il::Il2CppObject>, reference: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn GetMappings(context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::BidirectionalDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            inst fn GetReference(context: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn IsReferenced(context: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New();
            inst fn ResolveReference(context: __il::Gc<__il::Il2CppObject>, reference: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
