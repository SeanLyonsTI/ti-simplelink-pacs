#[doc = "Register `DTIME` writer"]
pub type W = crate::W<DtimeSpec>;
#[doc = "Field `MANT` writer - Mantissa"]
pub type MantW<'a, REG> = crate::FieldWriter<'a, REG, 31, u32>;
#[doc = "Field `EXP` writer - Exponent"]
pub type ExpW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bits 0:30 - Mantissa"]
    #[inline(always)]
    #[must_use]
    pub fn mant(&mut self) -> MantW<DtimeSpec> {
        MantW::new(self, 0)
    }
    #[doc = "Bit 31 - Exponent"]
    #[inline(always)]
    #[must_use]
    pub fn exp(&mut self) -> ExpW<DtimeSpec> {
        ExpW::new(self, 31)
    }
}
#[doc = "A delta time mechanism is implemented for RTC that allows the TIME value to be adjusted under software control. This is used by boot code to perform the compensation for reset duration (accomplished by adding MMR write to FCFG.generalTrims copylist to avoid ROM changes) TIME\\[50:-2\\]
is adjusted by TIME += sxt(MANT\\[30:0\\], 53) * 2^(22*EXP). In other words: (EXP==0): TIME is adjusted by MANT * 250 ns (range +/-134 s) (EXP==1): TIME is adjusted by MANT * 1.049 s (range +/- 35.7 yr) If used by an application to adjust RTC TIME value, the write to DTIME must occur as quickly as possible after an lftick event. It should also be followed by a write of 1 to SYSTIM.STATUS.SYNCUP to ensure that SYSTIM resynchronizes to the new RTC TIME value at the next lftick event.\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtime::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtimeSpec;
impl crate::RegisterSpec for DtimeSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dtime::W`](W) writer structure"]
impl crate::Writable for DtimeSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTIME to value 0"]
impl crate::Resettable for DtimeSpec {
    const RESET_VALUE: u32 = 0;
}
