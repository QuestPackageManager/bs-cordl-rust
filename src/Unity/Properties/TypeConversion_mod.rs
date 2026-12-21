use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeConversion")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConversion", feature = "Unity+Properties+TypeConversion")]
    class TypeConversion: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Properties+TypeConversion+PrimitiveConverters")]
            pub PrimitiveConverters = crate::Unity::Properties::TypeConversion_PrimitiveConverters;
        }
        methods {
            static fn Convert<TSource, TDestination>(value: __il::ByRefMut<TSource>) -> TDestination;
            static fn IsNumericType(t: __il::Gc<crate::System::Type>) -> bool;
            static fn Register<TSource, TDestination>(converter: __il::Gc<crate::Unity::Properties::TypeConverter_2<TSource, TDestination>>);
            static fn TryConvert<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
            static fn TryConvertToUnityEngineObject<TSource, TDestination>(source: TSource, destination: __il::ByRefMut<TDestination>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeConversion+PrimitiveConverters")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConversion/PrimitiveConverters", feature = "Unity+Properties+TypeConversion+PrimitiveConverters")]
    class TypeConversion_PrimitiveConverters: __il::Il2CppObject {
        methods {
            static fn Register();
            static fn RegisterBooleanConverters();
            static fn RegisterCharConverters();
            static fn RegisterFloat32Converters();
            static fn RegisterFloat64Converters();
            static fn RegisterInt16Converters();
            static fn RegisterInt32Converters();
            static fn RegisterInt64Converters();
            static fn RegisterInt8Converters();
            static fn RegisterObjectConverters();
            static fn RegisterStringConverters();
            static fn RegisterUInt16Converters();
            static fn RegisterUInt32Converters();
            static fn RegisterUInt64Converters();
            static fn RegisterUInt8Converters();
        }
    }
}
