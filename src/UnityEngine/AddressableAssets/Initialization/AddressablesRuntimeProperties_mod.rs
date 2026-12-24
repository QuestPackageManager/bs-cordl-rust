use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+Initialization+AddressablesRuntimeProperties"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Initialization", "AddressablesRuntimeProperties", feature = "UnityEngine+AddressableAssets+Initialization+AddressablesRuntimeProperties")]
    class AddressablesRuntimeProperties: __il::Il2CppObject {
        methods {
            static fn ClearCachedPropertyValues();
            static fn EvaluateProperty(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn EvaluateStringInternal(inputString: __il::Gc<__il::Il2CppString>, startDelimiter: __il::Il2CppChar, endDelimiter: __il::Il2CppChar, varFunc: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            static fn EvaluateString_Il2CppChar_Il2CppChar_Func_2_1(inputString: __il::Gc<__il::Il2CppString>, startDelimiter: __il::Il2CppChar, endDelimiter: __il::Il2CppChar, varFunc: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "EvaluateString";
            static fn EvaluateString_Il2CppString0(inputString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "EvaluateString";
            static fn GetAssemblies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::Assembly>>>;
            static fn GetCachedValueCount() -> i32;
            static fn SetPropertyValue(name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
        }
    }
}
