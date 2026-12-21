use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonDynamicContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonDynamicContract", feature = "Newtonsoft+Json+Serialization+JsonDynamicContract")]
    class JsonDynamicContract: crate::Newtonsoft::Json::Serialization::JsonContainerContract {
        fields {
            pub _Properties_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>,
            pub _PropertyNameResolver_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _callSiteGetters: __il::Gc<crate::Newtonsoft::Json::Utilities::ThreadSafeStore_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<__il::Gc<crate::System::Func_3<__il::Gc<crate::System::Runtime::CompilerServices::CallSite>, __il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>>>>,
            pub _callSiteSetters: __il::Gc<crate::Newtonsoft::Json::Utilities::ThreadSafeStore_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<__il::Gc<crate::System::Func_4<__il::Gc<crate::System::Runtime::CompilerServices::CallSite>, __il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>>>>,
        }
        methods {
            static fn CreateCallSiteGetter(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<__il::Gc<crate::System::Func_3<__il::Gc<crate::System::Runtime::CompilerServices::CallSite>, __il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>>;
            static fn CreateCallSiteSetter(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<__il::Gc<crate::System::Func_4<__il::Gc<crate::System::Runtime::CompilerServices::CallSite>, __il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>>;
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn TryGetMember(dynamicProvider: __il::Gc<crate::System::Dynamic::IDynamicMetaObjectProvider>, name: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn TrySetMember(dynamicProvider: __il::Gc<crate::System::Dynamic::IDynamicMetaObjectProvider>, name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Properties() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>;
            inst fn get_PropertyNameResolver() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn set_PropertyNameResolver(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
