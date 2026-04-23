#[doc = "Register `MCLKDIV` reader"]
pub type R = crate::R<MclkdivSpec>;
#[doc = "Register `MCLKDIV` writer"]
pub type W = crate::W<MclkdivSpec>;
#[doc = "Field `MDIV` reader - An unsigned factor of the division ratio used to generate MCLK \\[2-1024\\]: MCLK = MCUCLK/MDIV\\[Hz\\]
MCUCLK is upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If MDIV is odd the low phase of the clock is one MCUCLK period longer than the high phase."]
pub type MdivR = crate::FieldReader<u16>;
#[doc = "Field `MDIV` writer - An unsigned factor of the division ratio used to generate MCLK \\[2-1024\\]: MCLK = MCUCLK/MDIV\\[Hz\\]
MCUCLK is upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If MDIV is odd the low phase of the clock is one MCUCLK period longer than the high phase."]
pub type MdivW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - An unsigned factor of the division ratio used to generate MCLK \\[2-1024\\]: MCLK = MCUCLK/MDIV\\[Hz\\]
MCUCLK is upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If MDIV is odd the low phase of the clock is one MCUCLK period longer than the high phase."]
    #[inline(always)]
    pub fn mdiv(&self) -> MdivR {
        MdivR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - An unsigned factor of the division ratio used to generate MCLK \\[2-1024\\]: MCLK = MCUCLK/MDIV\\[Hz\\]
MCUCLK is upto 96MHz. A value of 0 is interpreted as 1024. A value of 1 is invalid. If MDIV is odd the low phase of the clock is one MCUCLK period longer than the high phase."]
    #[inline(always)]
    #[must_use]
    pub fn mdiv(&mut self) -> MdivW<MclkdivSpec> {
        MdivW::new(self, 0)
    }
}
#[doc = "This field configures MCLK division ratio\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mclkdiv::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mclkdiv::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MclkdivSpec;
impl crate::RegisterSpec for MclkdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mclkdiv::R`](R) reader structure"]
impl crate::Readable for MclkdivSpec {}
#[doc = "`write(|w| ..)` method takes [`mclkdiv::W`](W) writer structure"]
impl crate::Writable for MclkdivSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCLKDIV to value 0"]
impl crate::Resettable for MclkdivSpec {
    const RESET_VALUE: u32 = 0;
}
