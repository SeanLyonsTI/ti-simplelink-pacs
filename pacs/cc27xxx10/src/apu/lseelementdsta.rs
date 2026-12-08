#[doc = "Register `LSEELEMENTDSTA` reader"]
pub type R = crate::R<LseelementdstaSpec>;
#[doc = "Register `LSEELEMENTDSTA` writer"]
pub type W = crate::W<LseelementdstaSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
impl R {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&mut self) -> ValW<'_, LseelementdstaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`lseelementdsta::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lseelementdsta::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LseelementdstaSpec;
impl crate::RegisterSpec for LseelementdstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lseelementdsta::R`](R) reader structure"]
impl crate::Readable for LseelementdstaSpec {}
#[doc = "`write(|w| ..)` method takes [`lseelementdsta::W`](W) writer structure"]
impl crate::Writable for LseelementdstaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LSEELEMENTDSTA to value 0"]
impl crate::Resettable for LseelementdstaSpec {}
