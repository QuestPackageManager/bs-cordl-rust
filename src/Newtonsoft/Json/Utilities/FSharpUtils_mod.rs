use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+FSharpUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "FSharpUtils", feature = "Newtonsoft+Json+Utilities+FSharpUtils")]
    class FSharpUtils: __il::Il2CppObject {
        fields {
            pub _ofSeq: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _mapType: __il::Gc<crate::System::Type>,
            pub _FSharpCoreAssembly_k__BackingField: __il::Gc<crate::System::Reflection::Assembly>,
            pub _IsUnion_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _GetUnionCases_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _PreComputeUnionTagReader_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _PreComputeUnionReader_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _PreComputeUnionConstructor_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _GetUnionCaseInfoDeclaringType_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _GetUnionCaseInfoName_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _GetUnionCaseInfoTag_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _GetUnionCaseInfoFields_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
        }
        consts {
            FSharpListTypeName: &'static str = "FSharpList`1";
            FSharpMapTypeName: &'static str = "FSharpMap`2";
            FSharpSetTypeName: &'static str = "FSharpSet`1";
        }
        methods {
            inst fn BuildMapCreator<TKey, TValue>() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            static fn CreateFSharpFuncCall(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn CreateMap(keyType: __il::Gc<crate::System::Type>, valueType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn CreateSeq(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            static fn EnsureInitialized(fsharpCoreAssembly: __il::Gc<crate::System::Reflection::Assembly>);
            static fn GetMethodWithNonPublicFallback(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>, bindingFlags: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            ctor fn New(fsharpCoreAssembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn _ctor(fsharpCoreAssembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
            inst fn get_FSharpCoreAssembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn get_GetUnionCaseInfoDeclaringType() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_GetUnionCaseInfoFields() -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_GetUnionCaseInfoName() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_GetUnionCaseInfoTag() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_GetUnionCases() -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            static fn get_Instance() -> __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpUtils>;
            inst fn get_IsUnion() -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_PreComputeUnionConstructor() -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_PreComputeUnionReader() -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_PreComputeUnionTagReader() -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn set_FSharpCoreAssembly(value: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn set_GetUnionCaseInfoDeclaringType(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_GetUnionCaseInfoFields(value: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_GetUnionCaseInfoName(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_GetUnionCaseInfoTag(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_GetUnionCases(value: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_IsUnion(value: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_PreComputeUnionConstructor(value: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_PreComputeUnionReader(value: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_PreComputeUnionTagReader(value: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
        }
    }
}
