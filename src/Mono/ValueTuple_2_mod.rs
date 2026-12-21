use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+ValueTuple_2")]
cordl_type! {
    #[il2cpp("Mono", "ValueTuple`2", feature = "Mono+ValueTuple_2")]
    struct ValueTuple_2<T1, T2> {
        fields {
            pub Item1: T1,
            pub Item2: T2,
        }
    }
}
