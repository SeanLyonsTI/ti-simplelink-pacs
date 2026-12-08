#[doc = "Register `TGTNC` reader"]
pub type R = crate::R<TgtncSpec>;
#[doc = "Register `TGTNC` writer"]
pub type W = crate::W<TgtncSpec>;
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
    pub fn val(&mut self) -> ValW<'_, TgtncSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Target No Clear Use this register to read or write to TGT without clearing the RIS.ZERO and RIS.TGT interrupt.\n\nYou can [`read`](crate::Reg::read) this register and get [`tgtnc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tgtnc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TgtncSpec;
impl crate::RegisterSpec for TgtncSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tgtnc::R`](R) reader structure"]
impl crate::Readable for TgtncSpec {}
#[doc = "`write(|w| ..)` method takes [`tgtnc::W`](W) writer structure"]
impl crate::Writable for TgtncSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TGTNC to value 0x00ff_ffff"]
impl crate::Resettable for TgtncSpec {
    const RESET_VALUE: u32 = 0x00ff_ffff;
}
