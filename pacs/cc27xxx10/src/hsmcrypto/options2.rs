#[doc = "Register `OPTIONS2` reader"]
pub type R = crate::R<Options2Spec>;
#[doc = "Field `DESAES` reader - DES/AES combination crypto core available"]
pub type DesaesR = crate::BitReader;
#[doc = "Field `SHA` reader - SHA1/SHA2 combination core available"]
pub type ShaR = crate::BitReader;
#[doc = "Field `TRNG` reader - TRNG engine available"]
pub type TrngR = crate::BitReader;
#[doc = "Field `CRC` reader - CRC calculation available"]
pub type CrcR = crate::BitReader;
#[doc = "Field `PKCP` reader - PKCP Engine available"]
pub type PkcpR = crate::BitReader;
#[doc = "Field `CRNG` reader - CRNG engine available"]
pub type CrngR = crate::BitReader;
#[doc = "Field `CCPU` reader - C capable local cpu available"]
pub type CcpuR = crate::BitReader;
#[doc = "Field `PROGRAM` reader - Downloadable RAM based firmware program memory."]
pub type ProgramR = crate::BitReader;
#[doc = "Field `BUSIFC` reader - Bus interface type, 0b = 32-bit AHB, 1b = 32-bit AXI"]
pub type BusifcR = crate::BitReader;
#[doc = "Field `ADDCE1` reader - An additional crypto engine is available in hardware as custom engine1"]
pub type Addce1R = crate::BitReader;
#[doc = "Field `ADDCE2` reader - An additional crypto engine is available in hardware as custom engine2"]
pub type Addce2R = crate::BitReader;
#[doc = "Field `ADDCE3` reader - An additional crypto engine is available in hardware as custom engine3"]
pub type Addce3R = crate::BitReader;
#[doc = "Field `ADDCE4` reader - An additional crypto engine is available in hardware as custom engine4"]
pub type Addce4R = crate::BitReader;
#[doc = "Field `ADDCE5` reader - An additional crypto engine is available in hardware as custom engine5"]
pub type Addce5R = crate::BitReader;
#[doc = "Field `ADDCE6` reader - An additional crypto engine is available in hardware as custom engine6"]
pub type Addce6R = crate::BitReader;
#[doc = "Field `ADDCE7` reader - An additional crypto engine is available in hardware as custom engine7"]
pub type Addce7R = crate::BitReader;
#[doc = "Field `ADDCE8` reader - An additional crypto engine is available in hardware as custom engine8"]
pub type Addce8R = crate::BitReader;
#[doc = "Field `ADDCE9` reader - An additional crypto engine is available in hardware as custom engine9"]
pub type Addce9R = crate::BitReader;
#[doc = "Field `ADDCE10` reader - An additional crypto engine is available in hardware as custom engine10"]
pub type Addce10R = crate::BitReader;
impl R {
    #[doc = "Bit 0 - DES/AES combination crypto core available"]
    #[inline(always)]
    pub fn desaes(&self) -> DesaesR {
        DesaesR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - SHA1/SHA2 combination core available"]
    #[inline(always)]
    pub fn sha(&self) -> ShaR {
        ShaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - TRNG engine available"]
    #[inline(always)]
    pub fn trng(&self) -> TrngR {
        TrngR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - CRC calculation available"]
    #[inline(always)]
    pub fn crc(&self) -> CrcR {
        CrcR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - PKCP Engine available"]
    #[inline(always)]
    pub fn pkcp(&self) -> PkcpR {
        PkcpR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - CRNG engine available"]
    #[inline(always)]
    pub fn crng(&self) -> CrngR {
        CrngR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - C capable local cpu available"]
    #[inline(always)]
    pub fn ccpu(&self) -> CcpuR {
        CcpuR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Downloadable RAM based firmware program memory."]
    #[inline(always)]
    pub fn program(&self) -> ProgramR {
        ProgramR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Bus interface type, 0b = 32-bit AHB, 1b = 32-bit AXI"]
    #[inline(always)]
    pub fn busifc(&self) -> BusifcR {
        BusifcR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 16 - An additional crypto engine is available in hardware as custom engine1"]
    #[inline(always)]
    pub fn addce1(&self) -> Addce1R {
        Addce1R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - An additional crypto engine is available in hardware as custom engine2"]
    #[inline(always)]
    pub fn addce2(&self) -> Addce2R {
        Addce2R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - An additional crypto engine is available in hardware as custom engine3"]
    #[inline(always)]
    pub fn addce3(&self) -> Addce3R {
        Addce3R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - An additional crypto engine is available in hardware as custom engine4"]
    #[inline(always)]
    pub fn addce4(&self) -> Addce4R {
        Addce4R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - An additional crypto engine is available in hardware as custom engine5"]
    #[inline(always)]
    pub fn addce5(&self) -> Addce5R {
        Addce5R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - An additional crypto engine is available in hardware as custom engine6"]
    #[inline(always)]
    pub fn addce6(&self) -> Addce6R {
        Addce6R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - An additional crypto engine is available in hardware as custom engine7"]
    #[inline(always)]
    pub fn addce7(&self) -> Addce7R {
        Addce7R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - An additional crypto engine is available in hardware as custom engine8"]
    #[inline(always)]
    pub fn addce8(&self) -> Addce8R {
        Addce8R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - An additional crypto engine is available in hardware as custom engine9"]
    #[inline(always)]
    pub fn addce9(&self) -> Addce9R {
        Addce9R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - An additional crypto engine is available in hardware as custom engine10"]
    #[inline(always)]
    pub fn addce10(&self) -> Addce10R {
        Addce10R::new(((self.bits >> 25) & 1) != 0)
    }
}
#[doc = "Configured options(2)\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`options2::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Options2Spec;
impl crate::RegisterSpec for Options2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`options2::R`](R) reader structure"]
impl crate::Readable for Options2Spec {}
#[doc = "`reset()` method sets OPTIONS2 to value 0x0020_007c"]
impl crate::Resettable for Options2Spec {
    const RESET_VALUE: u32 = 0x0020_007c;
}
