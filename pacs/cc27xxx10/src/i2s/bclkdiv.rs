#[doc = "Register `BCLKDIV` reader"]
pub type R = crate::R<BclkdivSpec>;
#[doc = "Register `BCLKDIV` writer"]
pub type W = crate::W<BclkdivSpec>;
#[doc = "Field `BDIV` reader - An unsigned factor of the division ratio used to generate BCLK \\[2-1024\\]: BCLK = MCUCLK/BDIV\\[Hz\\] MCUCLK can be upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If BDIV is odd and FMTCFG.SMPLEDGE = 0, the low phase of the clock is one MCUCLK period longer than the high phase. If BDIV is odd and FMTCFG.SMPLEDGE = 1 , the high phase of the clock is one MCUCLK period longer than the low phase."]
pub type BdivR = crate::FieldReader<u16>;
#[doc = "Field `BDIV` writer - An unsigned factor of the division ratio used to generate BCLK \\[2-1024\\]: BCLK = MCUCLK/BDIV\\[Hz\\] MCUCLK can be upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If BDIV is odd and FMTCFG.SMPLEDGE = 0, the low phase of the clock is one MCUCLK period longer than the high phase. If BDIV is odd and FMTCFG.SMPLEDGE = 1 , the high phase of the clock is one MCUCLK period longer than the low phase."]
pub type BdivW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - An unsigned factor of the division ratio used to generate BCLK \\[2-1024\\]: BCLK = MCUCLK/BDIV\\[Hz\\] MCUCLK can be upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If BDIV is odd and FMTCFG.SMPLEDGE = 0, the low phase of the clock is one MCUCLK period longer than the high phase. If BDIV is odd and FMTCFG.SMPLEDGE = 1 , the high phase of the clock is one MCUCLK period longer than the low phase."]
    #[inline(always)]
    pub fn bdiv(&self) -> BdivR {
        BdivR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - An unsigned factor of the division ratio used to generate BCLK \\[2-1024\\]: BCLK = MCUCLK/BDIV\\[Hz\\] MCUCLK can be upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If BDIV is odd and FMTCFG.SMPLEDGE = 0, the low phase of the clock is one MCUCLK period longer than the high phase. If BDIV is odd and FMTCFG.SMPLEDGE = 1 , the high phase of the clock is one MCUCLK period longer than the low phase."]
    #[inline(always)]
    pub fn bdiv(&mut self) -> BdivW<'_, BclkdivSpec> {
        BdivW::new(self, 0)
    }
}
#[doc = "This field configures BCLK division ratio\n\nYou can [`read`](crate::Reg::read) this register and get [`bclkdiv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bclkdiv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BclkdivSpec;
impl crate::RegisterSpec for BclkdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bclkdiv::R`](R) reader structure"]
impl crate::Readable for BclkdivSpec {}
#[doc = "`write(|w| ..)` method takes [`bclkdiv::W`](W) writer structure"]
impl crate::Writable for BclkdivSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BCLKDIV to value 0"]
impl crate::Resettable for BclkdivSpec {}
