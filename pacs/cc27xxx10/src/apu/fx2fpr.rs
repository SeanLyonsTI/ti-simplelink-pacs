#[doc = "Register `FX2FPR` reader"]
pub type R = crate::R<Fx2fprSpec>;
#[doc = "Register `FX2FPR` writer"]
pub type W = crate::W<Fx2fprSpec>;
#[doc = "Field `R` reader - Internal. Only to be used through TI provided API."]
pub type RR = crate::FieldReader<u16>;
#[doc = "Field `R` writer - Internal. Only to be used through TI provided API."]
pub type RW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r(&self) -> RR {
        RR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn r(&mut self) -> RW<Fx2fprSpec> {
        RW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fx2fpr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fx2fpr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fx2fprSpec;
impl crate::RegisterSpec for Fx2fprSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fx2fpr::R`](R) reader structure"]
impl crate::Readable for Fx2fprSpec {}
#[doc = "`write(|w| ..)` method takes [`fx2fpr::W`](W) writer structure"]
impl crate::Writable for Fx2fprSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FX2FPR to value 0"]
impl crate::Resettable for Fx2fprSpec {
    const RESET_VALUE: u32 = 0;
}
