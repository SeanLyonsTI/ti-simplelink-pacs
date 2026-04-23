#[doc = "Register `TGT` reader"]
pub type R = crate::R<TgtSpec>;
#[doc = "Register `TGT` writer"]
pub type W = crate::W<TgtSpec>;
#[doc = "Field `VAL` reader - User defined counter target value."]
pub type ValR = crate::FieldReader<u32>;
#[doc = "Field `VAL` writer - User defined counter target value."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
impl R {
    #[doc = "Bits 0:23 - User defined counter target value."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:23 - User defined counter target value."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<TgtSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Target User defined counter target. A read or write to this register will clear the RIS.ZERO and RIS.TGT interrupt.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tgt::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tgt::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TgtSpec;
impl crate::RegisterSpec for TgtSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tgt::R`](R) reader structure"]
impl crate::Readable for TgtSpec {}
#[doc = "`write(|w| ..)` method takes [`tgt::W`](W) writer structure"]
impl crate::Writable for TgtSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TGT to value 0x00ff_ffff"]
impl crate::Resettable for TgtSpec {
    const RESET_VALUE: u32 = 0x00ff_ffff;
}
