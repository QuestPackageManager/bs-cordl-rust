use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Enumerable")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable", feature = "System+Linq+Enumerable")]
    class Enumerable: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Linq+Enumerable+Iterator_1")]
            pub Iterator_1<TSource> = crate::System::Linq::Enumerable_Iterator_1<TSource>;
            #[cfg(feature = "System+Linq+Enumerable+WhereArrayIterator_1")]
            pub WhereArrayIterator_1<TSource> = crate::System::Linq::Enumerable_WhereArrayIterator_1<TSource>;
            #[cfg(feature = "System+Linq+Enumerable+WhereEnumerableIterator_1")]
            pub WhereEnumerableIterator_1<TSource> = crate::System::Linq::Enumerable_WhereEnumerableIterator_1<TSource>;
            #[cfg(feature = "System+Linq+Enumerable+WhereListIterator_1")]
            pub WhereListIterator_1<TSource> = crate::System::Linq::Enumerable_WhereListIterator_1<TSource>;
            #[cfg(feature = "System+Linq+Enumerable+WhereSelectArrayIterator_2")]
            pub WhereSelectArrayIterator_2<TSource, TResult> = crate::System::Linq::Enumerable_WhereSelectArrayIterator_2<TSource, TResult>;
            #[cfg(feature = "System+Linq+Enumerable+WhereSelectEnumerableIterator_2")]
            pub WhereSelectEnumerableIterator_2<TSource, TResult> = crate::System::Linq::Enumerable_WhereSelectEnumerableIterator_2<TSource, TResult>;
            #[cfg(feature = "System+Linq+Enumerable+WhereSelectListIterator_2")]
            pub WhereSelectListIterator_2<TSource, TResult> = crate::System::Linq::Enumerable_WhereSelectListIterator_2<TSource, TResult>;
        }
        methods {
            static fn Aggregate<TSource, TAccumulate>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, seed: TAccumulate, func: __il::Gc<crate::System::Func_3<TAccumulate, TSource, TAccumulate>>) -> TAccumulate;
            static fn All<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> bool;
            static fn Any_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> bool = "Any";
            static fn Any_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> bool = "Any";
            static fn Append<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, element: TSource) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn AppendIterator<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, element: TSource) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Average(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> f64;
            static fn Cast<TResult>(source: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn CastIterator<TResult>(source: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn CombinePredicates<TSource>(predicate1: __il::Gc<crate::System::Func_2<TSource, bool>>, predicate2: __il::Gc<crate::System::Func_2<TSource, bool>>) -> __il::Gc<crate::System::Func_2<TSource, bool>>;
            static fn CombineSelectors<TSource, TMiddle, TResult>(selector1: __il::Gc<crate::System::Func_2<TSource, TMiddle>>, selector2: __il::Gc<crate::System::Func_2<TMiddle, TResult>>) -> __il::Gc<crate::System::Func_2<TSource, TResult>>;
            static fn Concat<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn ConcatIterator<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Contains_IEnumerable_1_TSource0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, value: TSource) -> bool = "Contains";
            static fn Contains_IEqualityComparer_1_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, value: TSource, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> bool = "Contains";
            static fn Count_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> i32 = "Count";
            static fn Count_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> i32 = "Count";
            static fn DefaultIfEmpty<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, defaultValue: TSource) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn DefaultIfEmptyIterator<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, defaultValue: TSource) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn DistinctIterator<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Distinct_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>> = "Distinct";
            static fn Distinct_IEqualityComparer_1_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>> = "Distinct";
            static fn ElementAt<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, index: i32) -> TSource;
            static fn Empty<TResult>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn Except<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn ExceptIterator<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn FirstOrDefault_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> TSource = "FirstOrDefault";
            static fn FirstOrDefault_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "FirstOrDefault";
            static fn First_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> TSource = "First";
            static fn First_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "First";
            static fn GroupBy<TSource, TKey>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Linq::IGrouping_2<TKey, TSource>>>>;
            static fn Intersect<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn IntersectIterator<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Last<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource;
            static fn LastOrDefault_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> TSource = "LastOrDefault";
            static fn LastOrDefault_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "LastOrDefault";
            static fn Max_Func_2_3<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, i32>>) -> i32 = "Max";
            static fn Max_Func_2_4<TSource, TResult>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> TResult = "Max";
            static fn Max_IEnumerable_1_0(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> i32 = "Max";
            static fn Max_IEnumerable_1_1(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<f32>>) -> f32 = "Max";
            static fn Max_IEnumerable_1_2<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "Max";
            static fn Min_Func_2_3<TSource, TResult>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> TResult = "Min";
            static fn Min_IEnumerable_1_0(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> i32 = "Min";
            static fn Min_IEnumerable_1_1(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<f32>>) -> f32 = "Min";
            static fn Min_IEnumerable_1_2<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "Min";
            static fn OfType<TResult>(source: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn OfTypeIterator<TResult>(source: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn OrderByDescending<TSource, TKey>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>) -> __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TSource>>;
            static fn OrderBy_IComparer_1_1<TSource, TKey>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) -> __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TSource>> = "OrderBy";
            static fn OrderBy_IEnumerable_1_Func_2_0<TSource, TKey>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>) -> __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TSource>> = "OrderBy";
            static fn Range(start: i32, count: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            static fn RangeIterator(start: i32, count: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            static fn Reverse<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn ReverseIterator<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Select<TSource, TResult>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn SelectMany<TSource, TResult>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn SelectManyIterator<TSource, TResult>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn SequenceEqual_IEnumerable_1_IEnumerable_1_0<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> bool = "SequenceEqual";
            static fn SequenceEqual_IEqualityComparer_1_1<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> bool = "SequenceEqual";
            static fn SingleOrDefault_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> TSource = "SingleOrDefault";
            static fn SingleOrDefault_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "SingleOrDefault";
            static fn Single_Func_2_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> TSource = "Single";
            static fn Single_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource = "Single";
            static fn Skip<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, count: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn SkipIterator<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, count: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Sum_Func_2_2<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, selector: __il::Gc<crate::System::Func_2<TSource, i32>>) -> i32 = "Sum";
            static fn Sum_IEnumerable_1_0(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> i32 = "Sum";
            static fn Sum_IEnumerable_1_1(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<f32>>) -> f32 = "Sum";
            static fn Take<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, count: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn TakeIterator<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, count: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn ThenBy<TSource, TKey>(source: __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>) -> __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TSource>>;
            static fn ToArray<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<__il::Il2CppArray<TSource>>;
            static fn ToDictionary_Func_2_1<TSource, TKey, TElement>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>, elementSelector: __il::Gc<crate::System::Func_2<TSource, TElement>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TElement>> = "ToDictionary";
            static fn ToDictionary_Func_2_IEqualityComparer_1_2<TSource, TKey, TElement>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>, elementSelector: __il::Gc<crate::System::Func_2<TSource, TElement>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TElement>> = "ToDictionary";
            static fn ToDictionary_IEnumerable_1_Func_2_0<TSource, TKey>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, keySelector: __il::Gc<crate::System::Func_2<TSource, TKey>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TSource>> = "ToDictionary";
            static fn ToHashSet_IEnumerable_1_0<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<TSource>> = "ToHashSet";
            static fn ToHashSet_IEqualityComparer_1_1<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<TSource>> = "ToHashSet";
            static fn ToList<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::List_1<TSource>>;
            static fn Union<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn UnionIterator<TSource>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TSource>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Where<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            static fn Zip<TFirst, TSecond, TResult>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TFirst>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSecond>>, resultSelector: __il::Gc<crate::System::Func_3<TFirst, TSecond, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            static fn ZipIterator<TFirst, TSecond, TResult>(first: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TFirst>>, second: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSecond>>, resultSelector: __il::Gc<crate::System::Func_3<TFirst, TSecond, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Enumerable+Iterator_1")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/Iterator`1", feature = "System+Linq+Enumerable+Iterator_1")]
    class Enumerable_Iterator_1<TSource>: __il::Il2CppObject, contract = Enumerable_Iterator_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TSource>,
            crate::System::Collections::Generic::IEnumerator_1<TSource>,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub threadId: i32,
            pub state: i32,
            pub current: TSource,
        }
        methods {
            abstract(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TSource>>;
            virtual(12) fn Dispose();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TSource>>;
            abstract(13) fn MoveNext() -> bool;
            ctor fn New();
            abstract(14) fn Select<TResult>(selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            abstract(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> TSource;
        }
    }
}
// The parent, `crate::System::Linq::Enumerable_Iterator_1<TSource>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Linq+Enumerable+WhereArrayIterator_1")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/WhereArrayIterator`1", feature = "System+Linq+Enumerable+WhereArrayIterator_1")]
    class Enumerable_WhereArrayIterator_1<TSource>: crate::System::Linq::Enumerable_Iterator_1<TSource>, parent_fields = 0x10 {
        __cordl_parent_threadId: i32,
        __cordl_parent_state: i32,
        __cordl_parent_current: TSource,
    } {
        fields {
            pub source: __il::Gc<__il::Il2CppArray<TSource>>,
            pub predicate: __il::Gc<crate::System::Func_2<TSource, bool>>,
            pub index: i32,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TSource>>;
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(source: __il::Gc<__il::Il2CppArray<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>);
            virtual(14) fn Select<TResult>(selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            virtual(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            inst fn _ctor(source: __il::Gc<__il::Il2CppArray<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) = ".ctor";
        }
    }
}
// The parent, `crate::System::Linq::Enumerable_Iterator_1<TSource>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Linq+Enumerable+WhereEnumerableIterator_1")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/WhereEnumerableIterator`1", feature = "System+Linq+Enumerable+WhereEnumerableIterator_1")]
    class Enumerable_WhereEnumerableIterator_1<TSource>: crate::System::Linq::Enumerable_Iterator_1<TSource>, parent_fields = 0x10 {
        __cordl_parent_threadId: i32,
        __cordl_parent_state: i32,
        __cordl_parent_current: TSource,
    } {
        fields {
            pub source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>,
            pub predicate: __il::Gc<crate::System::Func_2<TSource, bool>>,
            pub enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TSource>>,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TSource>>;
            virtual(12) fn Dispose();
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>);
            virtual(14) fn Select<TResult>(selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            virtual(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) = ".ctor";
        }
    }
}
// The parent, `crate::System::Linq::Enumerable_Iterator_1<TSource>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Linq+Enumerable+WhereListIterator_1")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/WhereListIterator`1", feature = "System+Linq+Enumerable+WhereListIterator_1")]
    class Enumerable_WhereListIterator_1<TSource>: crate::System::Linq::Enumerable_Iterator_1<TSource>, parent_fields = 0x10 {
        __cordl_parent_threadId: i32,
        __cordl_parent_state: i32,
        __cordl_parent_current: TSource,
    } {
        fields {
            pub source: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>,
            pub predicate: __il::Gc<crate::System::Func_2<TSource, bool>>,
            pub enumerator: crate::System::Collections::Generic::List_1_Enumerator<TSource>,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TSource>>;
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(source: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>);
            virtual(14) fn Select<TResult>(selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            virtual(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>;
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>) = ".ctor";
        }
    }
}
// The parent, `crate::System::Linq::Enumerable_Iterator_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Linq+Enumerable+WhereSelectArrayIterator_2")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/WhereSelectArrayIterator`2", feature = "System+Linq+Enumerable+WhereSelectArrayIterator_2")]
    class Enumerable_WhereSelectArrayIterator_2<TSource, TResult>: crate::System::Linq::Enumerable_Iterator_1<TResult>, parent_fields = 0x10 {
        __cordl_parent_threadId: i32,
        __cordl_parent_state: i32,
        __cordl_parent_current: TResult,
    } {
        fields {
            pub source: __il::Gc<__il::Il2CppArray<TSource>>,
            pub predicate: __il::Gc<crate::System::Func_2<TSource, bool>>,
            pub selector: __il::Gc<crate::System::Func_2<TSource, TResult>>,
            pub index: i32,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TResult>>;
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(source: __il::Gc<__il::Il2CppArray<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>);
            virtual(14) fn Select<TResult2>(selector: __il::Gc<crate::System::Func_2<TResult, TResult2>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult2>>;
            virtual(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TResult, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            inst fn _ctor(source: __il::Gc<__il::Il2CppArray<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) = ".ctor";
        }
    }
}
// The parent, `crate::System::Linq::Enumerable_Iterator_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Linq+Enumerable+WhereSelectEnumerableIterator_2")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/WhereSelectEnumerableIterator`2", feature = "System+Linq+Enumerable+WhereSelectEnumerableIterator_2")]
    class Enumerable_WhereSelectEnumerableIterator_2<TSource, TResult>: crate::System::Linq::Enumerable_Iterator_1<TResult>, parent_fields = 0x10 {
        __cordl_parent_threadId: i32,
        __cordl_parent_state: i32,
        __cordl_parent_current: TResult,
    } {
        fields {
            pub source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>,
            pub predicate: __il::Gc<crate::System::Func_2<TSource, bool>>,
            pub selector: __il::Gc<crate::System::Func_2<TSource, TResult>>,
            pub enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TSource>>,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TResult>>;
            virtual(12) fn Dispose();
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>);
            virtual(14) fn Select<TResult2>(selector: __il::Gc<crate::System::Func_2<TResult, TResult2>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult2>>;
            virtual(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TResult, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) = ".ctor";
        }
    }
}
// The parent, `crate::System::Linq::Enumerable_Iterator_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Linq+Enumerable+WhereSelectListIterator_2")]
cordl_type! {
    #[il2cpp("System.Linq", "Enumerable/WhereSelectListIterator`2", feature = "System+Linq+Enumerable+WhereSelectListIterator_2")]
    class Enumerable_WhereSelectListIterator_2<TSource, TResult>: crate::System::Linq::Enumerable_Iterator_1<TResult>, parent_fields = 0x10 {
        __cordl_parent_threadId: i32,
        __cordl_parent_state: i32,
        __cordl_parent_current: TResult,
    } {
        fields {
            pub source: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>,
            pub predicate: __il::Gc<crate::System::Func_2<TSource, bool>>,
            pub selector: __il::Gc<crate::System::Func_2<TSource, TResult>>,
            pub enumerator: crate::System::Collections::Generic::List_1_Enumerator<TSource>,
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<crate::System::Linq::Enumerable_Iterator_1<TResult>>;
            virtual(13) fn MoveNext() -> bool;
            ctor fn New(source: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>);
            virtual(14) fn Select<TResult2>(selector: __il::Gc<crate::System::Func_2<TResult, TResult2>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult2>>;
            virtual(15) fn Where(predicate: __il::Gc<crate::System::Func_2<TResult, bool>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>;
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>, predicate: __il::Gc<crate::System::Func_2<TSource, bool>>, selector: __il::Gc<crate::System::Func_2<TSource, TResult>>) = ".ctor";
        }
    }
}
