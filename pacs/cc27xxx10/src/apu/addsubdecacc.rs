#[doc = "Register `ADDSUBDECACC` reader"]
pub type R = crate::R<AddsubdecaccSpec>;
#[doc = "Register `ADDSUBDECACC` writer"]
pub type W = crate::W<AddsubdecaccSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, AddsubdecaccSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`addsubdecacc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addsubdecacc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AddsubdecaccSpec;
impl crate::RegisterSpec for AddsubdecaccSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`addsubdecacc::R`](R) reader structure"]
impl crate::Readable for AddsubdecaccSpec {}
#[doc = "`write(|w| ..)` method takes [`addsubdecacc::W`](W) writer structure"]
impl crate::Writable for AddsubdecaccSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ADDSUBDECACC to value 0"]
impl crate::Resettable for AddsubdecaccSpec {}
