#[doc = "Register `SYSTEM_ACCESS_ENTRY` reader"]
pub type R = crate::R<SystemAccessEntrySpec>;
#[doc = "Register `SYSTEM_ACCESS_ENTRY` writer"]
pub type W = crate::W<SystemAccessEntrySpec>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new(self.bits)
    }
}
impl W {}
#[doc = "SYSTEM ACCESS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`system_access_entry::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`system_access_entry::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystemAccessEntrySpec;
impl crate::RegisterSpec for SystemAccessEntrySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`system_access_entry::R`](R) reader structure"]
impl crate::Readable for SystemAccessEntrySpec {}
#[doc = "`write(|w| ..)` method takes [`system_access_entry::W`](W) writer structure"]
impl crate::Writable for SystemAccessEntrySpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SYSTEM_ACCESS_ENTRY to value 0x01"]
impl crate::Resettable for SystemAccessEntrySpec {
    const RESET_VALUE: u32 = 0x01;
}
