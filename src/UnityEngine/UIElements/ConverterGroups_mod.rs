use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ConverterGroups")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ConverterGroups", feature = "UnityEngine+UIElements+ConverterGroups")]
    class ConverterGroups: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+ConverterGroups+Unsafe")]
            pub Unsafe = crate::UnityEngine::UIElements::ConverterGroups_Unsafe;
        }
        methods {
            static fn TryConvert<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ConverterGroups+Unsafe")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ConverterGroups/Unsafe", feature = "UnityEngine+UIElements+ConverterGroups+Unsafe")]
    struct ConverterGroups_Unsafe, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn LazyRegisterGlobal(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, converterDelegate: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Delegate>>>);
        }
    }
}
