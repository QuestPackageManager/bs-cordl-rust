use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+IOrderedEnumerable_1")]
cordl_type! {
    #[il2cpp("System.Linq", "IOrderedEnumerable`1", feature = "System+Linq+IOrderedEnumerable_1")]
    interface IOrderedEnumerable_1<TElement>, contract = IOrderedEnumerable_1_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TElement>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn CreateOrderedEnumerable<TKey>(keySelector: __il::Gc<crate::System::Func_2<TElement, TKey>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>, descending: bool) -> __il::Gc<crate::System::Linq::IOrderedEnumerable_1<TElement>>;
        }
    }
}
