#[doc = "Register `FPCAR` reader"]
pub type R = crate::R<FpcarSpec>;
#[doc = "Register `FPCAR` writer"]
pub type W = crate::W<FpcarSpec>;
#[doc = "Field `RES0` reader - Reserved, RES0"]
pub type Res0R = crate::FieldReader;
#[doc = "Field `ADDRESS` reader - The location of the unpopulated floating-point register space allocated on an exception stack frame"]
pub type AddressR = crate::FieldReader<u32>;
#[doc = "Field `ADDRESS` writer - The location of the unpopulated floating-point register space allocated on an exception stack frame"]
pub type AddressW<'a, REG> = crate::FieldWriter<'a, REG, 29, u32>;
impl R {
    #[doc = "Bits 0:2 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0(&self) -> Res0R {
        Res0R::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:31 - The location of the unpopulated floating-point register space allocated on an exception stack frame"]
    #[inline(always)]
    pub fn address(&self) -> AddressR {
        AddressR::new((self.bits >> 3) & 0x1fff_ffff)
    }
}
impl W {
    #[doc = "Bits 3:31 - The location of the unpopulated floating-point register space allocated on an exception stack frame"]
    #[inline(always)]
    pub fn address(&mut self) -> AddressW<'_, FpcarSpec> {
        AddressW::new(self, 3)
    }
}
#[doc = "Holds the location of the unpopulated floating-point register space allocated on an exception stack frame\n\nYou can [`read`](crate::Reg::read) this register and get [`fpcar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fpcar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FpcarSpec;
impl crate::RegisterSpec for FpcarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fpcar::R`](R) reader structure"]
impl crate::Readable for FpcarSpec {}
#[doc = "`write(|w| ..)` method takes [`fpcar::W`](W) writer structure"]
impl crate::Writable for FpcarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FPCAR to value 0"]
impl crate::Resettable for FpcarSpec {}
