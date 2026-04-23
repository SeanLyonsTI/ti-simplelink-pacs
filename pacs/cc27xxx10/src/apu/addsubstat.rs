#[doc = "Register `ADDSUBSTAT` reader"]
pub type R = crate::R<AddsubstatSpec>;
#[doc = "Register `ADDSUBSTAT` writer"]
pub type W = crate::W<AddsubstatSpec>;
#[doc = "Field `LASTSIGNRE` reader - Internal. Only to be used through TI provided API."]
pub type LastsignreR = crate::BitReader;
#[doc = "Field `LASTSIGNIM` reader - Internal. Only to be used through TI provided API."]
pub type LastsignimR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lastsignre(&self) -> LastsignreR {
        LastsignreR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lastsignim(&self) -> LastsignimR {
        LastsignimR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`addsubstat::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`addsubstat::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AddsubstatSpec;
impl crate::RegisterSpec for AddsubstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`addsubstat::R`](R) reader structure"]
impl crate::Readable for AddsubstatSpec {}
#[doc = "`write(|w| ..)` method takes [`addsubstat::W`](W) writer structure"]
impl crate::Writable for AddsubstatSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ADDSUBSTAT to value 0"]
impl crate::Resettable for AddsubstatSpec {
    const RESET_VALUE: u32 = 0;
}
