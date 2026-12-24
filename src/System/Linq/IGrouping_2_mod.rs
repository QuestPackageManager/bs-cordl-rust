use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+IGrouping_2")]
cordl_type! {
    #[il2cpp("System.Linq", "IGrouping`2", feature = "System+Linq+IGrouping_2")]
    interface IGrouping_2<TKey, TElement>, contract = IGrouping_2_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<TElement>,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn get_Key() -> TKey;
        }
    }
}
