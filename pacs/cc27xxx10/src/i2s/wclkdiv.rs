#[doc = "Register `WCLKDIV` reader"]
pub type R = crate::R<WclkdivSpec>;
#[doc = "Register `WCLKDIV` writer"]
pub type W = crate::W<WclkdivSpec>;
#[doc = "Field `WDIV` reader - If CLKCTL.WCLKPHASE = 0, Single phase. WCLK is high one BCLK period and low WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. WCLK = MCUCLK / BDIV*(WDIV\\[9:0\\]
+ 1) \\[Hz\\]
MCUCLK upto 96MHz. If \\[CLKCTL.WCLKPHASE.*\\]
= 1, Dual phase. Each phase on WCLK (50% duty cycle) is WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. **WCLK **= **MCUCLK **/ BDIV*(2*WDIV\\[9:0\\]) \\[Hz\\]
If \\[CLKCTL.WCLKPHASE.*\\]
= 2, User defined. WCLK is high WDIV\\[7:0\\]
(unsigned, \\[1-255\\]) BCLK periods and low WDIV\\[15:8\\]
(unsigned, \\[1-255\\]) BCLK periods. WCLK = **MCUCLK **/ (BDIV*(WDIV\\[7:0\\]
+ WDIV\\[15:8\\]) \\[Hz\\]"]
pub type WdivR = crate::FieldReader<u16>;
#[doc = "Field `WDIV` writer - If CLKCTL.WCLKPHASE = 0, Single phase. WCLK is high one BCLK period and low WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. WCLK = MCUCLK / BDIV*(WDIV\\[9:0\\]
+ 1) \\[Hz\\]
MCUCLK upto 96MHz. If \\[CLKCTL.WCLKPHASE.*\\]
= 1, Dual phase. Each phase on WCLK (50% duty cycle) is WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. **WCLK **= **MCUCLK **/ BDIV*(2*WDIV\\[9:0\\]) \\[Hz\\]
If \\[CLKCTL.WCLKPHASE.*\\]
= 2, User defined. WCLK is high WDIV\\[7:0\\]
(unsigned, \\[1-255\\]) BCLK periods and low WDIV\\[15:8\\]
(unsigned, \\[1-255\\]) BCLK periods. WCLK = **MCUCLK **/ (BDIV*(WDIV\\[7:0\\]
+ WDIV\\[15:8\\]) \\[Hz\\]"]
pub type WdivW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - If CLKCTL.WCLKPHASE = 0, Single phase. WCLK is high one BCLK period and low WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. WCLK = MCUCLK / BDIV*(WDIV\\[9:0\\]
+ 1) \\[Hz\\]
MCUCLK upto 96MHz. If \\[CLKCTL.WCLKPHASE.*\\]
= 1, Dual phase. Each phase on WCLK (50% duty cycle) is WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. **WCLK **= **MCUCLK **/ BDIV*(2*WDIV\\[9:0\\]) \\[Hz\\]
If \\[CLKCTL.WCLKPHASE.*\\]
= 2, User defined. WCLK is high WDIV\\[7:0\\]
(unsigned, \\[1-255\\]) BCLK periods and low WDIV\\[15:8\\]
(unsigned, \\[1-255\\]) BCLK periods. WCLK = **MCUCLK **/ (BDIV*(WDIV\\[7:0\\]
+ WDIV\\[15:8\\]) \\[Hz\\]"]
    #[inline(always)]
    pub fn wdiv(&self) -> WdivR {
        WdivR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - If CLKCTL.WCLKPHASE = 0, Single phase. WCLK is high one BCLK period and low WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. WCLK = MCUCLK / BDIV*(WDIV\\[9:0\\]
+ 1) \\[Hz\\]
MCUCLK upto 96MHz. If \\[CLKCTL.WCLKPHASE.*\\]
= 1, Dual phase. Each phase on WCLK (50% duty cycle) is WDIV\\[9:0\\]
(unsigned, \\[1-1023\\]) BCLK periods. **WCLK **= **MCUCLK **/ BDIV*(2*WDIV\\[9:0\\]) \\[Hz\\]
If \\[CLKCTL.WCLKPHASE.*\\]
= 2, User defined. WCLK is high WDIV\\[7:0\\]
(unsigned, \\[1-255\\]) BCLK periods and low WDIV\\[15:8\\]
(unsigned, \\[1-255\\]) BCLK periods. WCLK = **MCUCLK **/ (BDIV*(WDIV\\[7:0\\]
+ WDIV\\[15:8\\]) \\[Hz\\]"]
    #[inline(always)]
    #[must_use]
    pub fn wdiv(&mut self) -> WdivW<WclkdivSpec> {
        WdivW::new(self, 0)
    }
}
#[doc = "This field configures WCLK division ratio\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wclkdiv::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wclkdiv::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WclkdivSpec;
impl crate::RegisterSpec for WclkdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wclkdiv::R`](R) reader structure"]
impl crate::Readable for WclkdivSpec {}
#[doc = "`write(|w| ..)` method takes [`wclkdiv::W`](W) writer structure"]
impl crate::Writable for WclkdivSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets WCLKDIV to value 0"]
impl crate::Resettable for WclkdivSpec {
    const RESET_VALUE: u32 = 0;
}
