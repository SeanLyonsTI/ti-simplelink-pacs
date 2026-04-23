#[doc = "Register `DCDCSTAT` reader"]
pub type R = crate::R<DcdcstatSpec>;
#[doc = "Field `LOAD` reader - This indicates DCDC load meter output value in percentage scale. Applicable range is 'd1 to 'd100."]
pub type LoadR = crate::FieldReader;
#[doc = "Field `IPEAK` reader - DCDC IPEAK value. This value is same as what is programmed in SYS0:TMUTE4.IPEAK when adaptive IPEAK adjustment scheme is not enabled, and it shows current IPEAK value applied by hardware when adaptive IPEAK adjustment scheme is enabled. Note: Software can only support IPEAK = 1"]
pub type IpeakR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:6 - This indicates DCDC load meter output value in percentage scale. Applicable range is 'd1 to 'd100."]
    #[inline(always)]
    pub fn load(&self) -> LoadR {
        LoadR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 8:10 - DCDC IPEAK value. This value is same as what is programmed in SYS0:TMUTE4.IPEAK when adaptive IPEAK adjustment scheme is not enabled, and it shows current IPEAK value applied by hardware when adaptive IPEAK adjustment scheme is enabled. Note: Software can only support IPEAK = 1"]
    #[inline(always)]
    pub fn ipeak(&self) -> IpeakR {
        IpeakR::new(((self.bits >> 8) & 7) as u8)
    }
}
#[doc = "DCDC status register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcdcstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcdcstatSpec;
impl crate::RegisterSpec for DcdcstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcdcstat::R`](R) reader structure"]
impl crate::Readable for DcdcstatSpec {}
#[doc = "`reset()` method sets DCDCSTAT to value 0"]
impl crate::Resettable for DcdcstatSpec {
    const RESET_VALUE: u32 = 0;
}
