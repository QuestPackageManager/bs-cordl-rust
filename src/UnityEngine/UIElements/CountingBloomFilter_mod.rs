use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CountingBloomFilter")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CountingBloomFilter", feature = "UnityEngine+UIElements+CountingBloomFilter")]
    struct CountingBloomFilter {
        fields {
            pub m_Counters: crate::UnityEngine::UIElements::CountingBloomFilter__m_Counters_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+CountingBloomFilter+_m_Counters_e__FixedBuffer")]
            pub _m_Counters_e__FixedBuffer = crate::UnityEngine::UIElements::CountingBloomFilter__m_Counters_e__FixedBuffer;
        }
        methods {
            inst fn AdjustSlot(index: u32, increment: bool);
            inst fn ContainsHash(hash: u32) -> bool;
            inst fn Hash1(hash: u32) -> u32;
            inst fn Hash2(hash: u32) -> u32;
            inst fn InsertHash(hash: u32);
            inst fn IsSlotEmpty(index: u32) -> bool;
            inst fn RemoveHash(hash: u32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+CountingBloomFilter+_m_Counters_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CountingBloomFilter/<m_Counters>e__FixedBuffer", feature = "UnityEngine+UIElements+CountingBloomFilter+_m_Counters_e__FixedBuffer")]
    struct CountingBloomFilter__m_Counters_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<16383, u8>,
        }
    }
}
