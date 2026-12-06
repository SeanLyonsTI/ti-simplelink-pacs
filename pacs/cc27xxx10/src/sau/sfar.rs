#[doc = "Register `SFAR` reader"]
pub type R = crate::R<SfarSpec>;
#[doc = "Register `SFAR` writer"]
pub type W = crate::W<SfarSpec>;
#[doc = "Field `ADDRESS` reader - The address of an access that caused a attribution unit violation. This field is only valid when SFSR.SFARVALID is set. This allows the actual flip flops associated with this register to be shared with other fault address registers. If an implementation chooses to share the storage in this way, care must be taken to not leak Secure address information to the Non-secure state. One way of achieving this is to share the SFAR register with the MMFAR_S register, which is not accessible to the Non-secure state"]
pub type AddressR = crate::FieldReader<u32>;
#[doc = "Field `ADDRESS` writer - The address of an access that caused a attribution unit violation. This field is only valid when SFSR.SFARVALID is set. This allows the actual flip flops associated with this register to be shared with other fault address registers. If an implementation chooses to share the storage in this way, care must be taken to not leak Secure address information to the Non-secure state. One way of achieving this is to share the SFAR register with the MMFAR_S register, which is not accessible to the Non-secure state"]
pub type AddressW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The address of an access that caused a attribution unit violation. This field is only valid when SFSR.SFARVALID is set. This allows the actual flip flops associated with this register to be shared with other fault address registers. If an implementation chooses to share the storage in this way, care must be taken to not leak Secure address information to the Non-secure state. One way of achieving this is to share the SFAR register with the MMFAR_S register, which is not accessible to the Non-secure state"]
    #[inline(always)]
    pub fn address(&self) -> AddressR {
        AddressR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The address of an access that caused a attribution unit violation. This field is only valid when SFSR.SFARVALID is set. This allows the actual flip flops associated with this register to be shared with other fault address registers. If an implementation chooses to share the storage in this way, care must be taken to not leak Secure address information to the Non-secure state. One way of achieving this is to share the SFAR register with the MMFAR_S register, which is not accessible to the Non-secure state"]
    #[inline(always)]
    pub fn address(&mut self) -> AddressW<'_, SfarSpec> {
        AddressW::new(self, 0)
    }
}
#[doc = "Shows the address of the memory location that caused a Security violation\n\nYou can [`read`](crate::Reg::read) this register and get [`sfar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sfar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SfarSpec;
impl crate::RegisterSpec for SfarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sfar::R`](R) reader structure"]
impl crate::Readable for SfarSpec {}
#[doc = "`write(|w| ..)` method takes [`sfar::W`](W) writer structure"]
impl crate::Writable for SfarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SFAR to value 0"]
impl crate::Resettable for SfarSpec {}
