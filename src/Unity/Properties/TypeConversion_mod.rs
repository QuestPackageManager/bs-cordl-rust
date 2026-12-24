use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeConversion")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConversion", feature = "Unity+Properties+TypeConversion")]
    class TypeConversion: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Properties+TypeConversion+PrimitiveConverters")]
            pub PrimitiveConverters = crate::Unity::Properties::TypeConversion_PrimitiveConverters;
            #[cfg(feature = "Unity+Properties+TypeConversion+PrimitivesConverters")]
            pub PrimitivesConverters = crate::Unity::Properties::TypeConversion_PrimitivesConverters;
            #[cfg(feature = "Unity+Properties+TypeConversion+Unsafe")]
            pub Unsafe = crate::Unity::Properties::TypeConversion_Unsafe;
        }
        methods {
            static fn IsNumericType(t: __il::Gc<crate::System::Type>) -> bool;
            static fn TryConvertEnum<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
            static fn TryConvertNullable<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
            static fn TryConvertToUnityEngineObject<TSource, TDestination>(source: TSource, destination: __il::ByRefMut<TDestination>) -> bool;
            static fn TryConvert_ByRefMut0<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool = "TryConvert";
            static fn TryConvert_ByRef_ByRefMut1<TSource, TDestination>(registry: __il::ByRef<crate::Unity::Properties::ConversionRegistry>, source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool = "TryConvert";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeConversion+PrimitiveConverters")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConversion/PrimitiveConverters", feature = "Unity+Properties+TypeConversion+PrimitiveConverters")]
    class TypeConversion_PrimitiveConverters: __il::Il2CppObject {
        methods {
            static fn Register();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeConversion+PrimitivesConverters")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConversion/PrimitivesConverters", feature = "Unity+Properties+TypeConversion+PrimitivesConverters")]
    class TypeConversion_PrimitivesConverters: __il::Il2CppObject {
        methods {
            static fn DoConvert_ByRefMut0<TDestination>(source: __il::ByRefMut<bool>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut1<TDestination>(source: __il::ByRefMut<u8>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut10<TDestination>(source: __il::ByRefMut<u16>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut11<TDestination>(source: __il::ByRefMut<u32>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut12<TDestination>(source: __il::ByRefMut<u64>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut2<TDestination>(source: __il::ByRefMut<__il::Il2CppChar>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut3<TDestination>(source: __il::ByRefMut<f64>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut4<TDestination>(source: __il::ByRefMut<i16>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut5<TDestination>(source: __il::ByRefMut<i32>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut6<TDestination>(source: __il::ByRefMut<i64>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut7<TDestination>(source: __il::ByRefMut<i8>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut8<TDestination>(source: __il::ByRefMut<f32>) -> TDestination = "DoConvert";
            static fn DoConvert_ByRefMut9<TDestination>(source: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> TDestination = "DoConvert";
            static fn TryConvertPrimitiveOrString<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeConversion+Unsafe")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConversion/Unsafe", feature = "Unity+Properties+TypeConversion+Unsafe")]
    struct TypeConversion_Unsafe, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn LazyRegister(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>, getConverterDelegate: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Delegate>>>);
        }
    }
}
