use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DynamicUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DynamicUtils", feature = "Newtonsoft+Json+Utilities+DynamicUtils")]
    class DynamicUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+DynamicUtils+BinderWrapper")]
            pub BinderWrapper = crate::Newtonsoft::Json::Utilities::DynamicUtils_BinderWrapper;
        }
        methods {
            static fn GetDynamicMemberNames(dynamicProvider: __il::Gc<crate::System::Dynamic::IDynamicMetaObjectProvider>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DynamicUtils+BinderWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DynamicUtils/BinderWrapper", feature = "Newtonsoft+Json+Utilities+DynamicUtils+BinderWrapper")]
    class DynamicUtils_BinderWrapper: __il::Il2CppObject {
        consts {
            BinderTypeName: &'static str = "Microsoft.CSharp.RuntimeBinder.Binder, Microsoft.CSharp, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a";
            CSharpArgumentInfoFlagsTypeName: &'static str = "Microsoft.CSharp.RuntimeBinder.CSharpArgumentInfoFlags, Microsoft.CSharp, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a";
            CSharpArgumentInfoTypeName: &'static str = "Microsoft.CSharp.RuntimeBinder.CSharpArgumentInfo, Microsoft.CSharp, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a";
            CSharpAssemblyName: &'static str = "Microsoft.CSharp, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a";
            CSharpBinderFlagsTypeName: &'static str = "Microsoft.CSharp.RuntimeBinder.CSharpBinderFlags, Microsoft.CSharp, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a";
        }
        methods {
            static fn CreateMemberCalls();
            static fn CreateSharpArgumentInfoArray(values: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetMember(name: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>;
            static fn Init();
            static fn SetMember(name: __il::Gc<__il::Il2CppString>, context: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>;
        }
    }
}
