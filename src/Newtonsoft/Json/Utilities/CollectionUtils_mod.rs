use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+CollectionUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "CollectionUtils", feature = "Newtonsoft+Json+Utilities+CollectionUtils")]
    class CollectionUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+CollectionUtils+EmptyArrayContainer_1")]
            pub EmptyArrayContainer_1<T> = crate::Newtonsoft::Json::Utilities::CollectionUtils_EmptyArrayContainer_1<T>;
        }
        methods {
            static fn AddDistinct_IEqualityComparer_1_1<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, value: T, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>) -> bool = "AddDistinct";
            static fn AddDistinct_IList_1_T0<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, value: T) -> bool = "AddDistinct";
            static fn AddRange<T>(initial: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            static fn AddRangeDistinct<T>(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>) -> bool;
            static fn ArrayEmpty<T>() -> __il::Gc<__il::Il2CppArray<T>>;
            static fn Contains<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, value: T, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> bool;
            static fn ContainsValue<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, value: TSource, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> bool;
            static fn CopyFromJaggedToMultidimensionalArray(values: __il::Gc<crate::System::Collections::IList>, multidimensionalArray: __il::Gc<crate::System::Array>, indices: __il::Gc<__il::Il2CppArray<i32>>);
            static fn FastReverse<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            static fn GetDimensions(values: __il::Gc<crate::System::Collections::IList>, dimensionsCount: i32) -> __il::Gc<crate::System::Collections::Generic::IList_1<i32>>;
            static fn IndexOf<T>(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, predicate: __il::Gc<crate::System::Func_2<T, bool>>) -> i32;
            static fn IndexOfReference<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, item: T) -> i32;
            static fn IsDictionaryType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNullOrEmpty<T>(collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>) -> bool;
            static fn JaggedArrayGetValue(values: __il::Gc<crate::System::Collections::IList>, indices: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject>;
            static fn ResolveEnumerableCollectionConstructor_Type1(collectionType: __il::Gc<crate::System::Type>, collectionItemType: __il::Gc<crate::System::Type>, constructorArgumentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::ConstructorInfo> = "ResolveEnumerableCollectionConstructor";
            static fn ResolveEnumerableCollectionConstructor_Type_Type0(collectionType: __il::Gc<crate::System::Type>, collectionItemType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::ConstructorInfo> = "ResolveEnumerableCollectionConstructor";
            static fn ToMultidimensionalArray(values: __il::Gc<crate::System::Collections::IList>, _cordl_type: __il::Gc<crate::System::Type>, rank: i32) -> __il::Gc<crate::System::Array>;
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+CollectionUtils+EmptyArrayContainer_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "CollectionUtils/EmptyArrayContainer`1", feature = "Newtonsoft+Json+Utilities+CollectionUtils+EmptyArrayContainer_1")]
    class CollectionUtils_EmptyArrayContainer_1<T>: __il::Il2CppObject {}
}
