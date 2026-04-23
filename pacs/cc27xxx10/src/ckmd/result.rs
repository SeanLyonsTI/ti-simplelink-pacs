#[doc = "Register `RESULT` reader"]
pub type R = crate::R<ResultSpec>;
#[doc = "Field `VALUE` reader - TDC conversion result. The result of the TDC conversion is given in number of clock edges of the clock source selected in \\[IPSPECIFIC.CKM.TDCCLKSEL.REFCLK\\]. Both rising and falling edges are counted. Note that \\[TDC.SATCFG.LIMIT\\]
is given in periods, while VALUE is given in edges (periods*2). If TDC counter saturates, VALUE is slightly higher than \\[TDC.SATCFG.LIMIT\\]*2, as it takes a non-zero time to stop the measurement. Hence, the maximum value of this field becomes slightly higher than 2^31 (2^30 periods*2) if you configure \\[TDC.SATCFG.LIMIT\\]
to R30."]
pub type ValueR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - TDC conversion result. The result of the TDC conversion is given in number of clock edges of the clock source selected in \\[IPSPECIFIC.CKM.TDCCLKSEL.REFCLK\\]. Both rising and falling edges are counted. Note that \\[TDC.SATCFG.LIMIT\\]
is given in periods, while VALUE is given in edges (periods*2). If TDC counter saturates, VALUE is slightly higher than \\[TDC.SATCFG.LIMIT\\]*2, as it takes a non-zero time to stop the measurement. Hence, the maximum value of this field becomes slightly higher than 2^31 (2^30 periods*2) if you configure \\[TDC.SATCFG.LIMIT\\]
to R30."]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new(self.bits)
    }
}
#[doc = "Result Result of last TDC conversion.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`result::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ResultSpec;
impl crate::RegisterSpec for ResultSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`result::R`](R) reader structure"]
impl crate::Readable for ResultSpec {}
#[doc = "`reset()` method sets RESULT to value 0x02"]
impl crate::Resettable for ResultSpec {
    const RESET_VALUE: u32 = 0x02;
}
