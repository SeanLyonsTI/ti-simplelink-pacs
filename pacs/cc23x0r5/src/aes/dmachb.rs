#[doc = "Register `DMACHB` reader"]
pub type R = crate::R<DmachbSpec>;
#[doc = "Register `DMACHB` writer"]
pub type W = crate::W<DmachbSpec>;
#[doc = "Field `VAL` reader - Value transferred through DMA Channel B"]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - Value transferred through DMA Channel B"]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Value transferred through DMA Channel B"]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Value transferred through DMA Channel B"]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, DmachbSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "DMA Channel B data transfer DMA accesses this register to read or write contents from sequential addresses specifed by DMA.ADRCHB.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmachb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmachb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmachbSpec;
impl crate::RegisterSpec for DmachbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmachb::R`](R) reader structure"]
impl crate::Readable for DmachbSpec {}
#[doc = "`write(|w| ..)` method takes [`dmachb::W`](W) writer structure"]
impl crate::Writable for DmachbSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACHB to value 0"]
impl crate::Resettable for DmachbSpec {}
