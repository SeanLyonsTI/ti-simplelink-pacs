#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 FLBLCK CFG\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    #[doc = "1: Configuration registers are open for writing"]
    Dis = 1,
    #[doc = "0: Configuration registers are locked for writing"]
    En = 0,
}
impl From<Lock> for bool {
    #[inline(always)]
    fn from(variant: Lock) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOCK` reader - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 FLBLCK CFG"]
pub type LockR = crate::BitReader<Lock>;
impl LockR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lock {
        match self.bits {
            true => Lock::Dis,
            false => Lock::En,
        }
    }
    #[doc = "Configuration registers are open for writing"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lock::Dis
    }
    #[doc = "Configuration registers are locked for writing"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lock::En
    }
}
#[doc = "Field `LOCK` writer - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 FLBLCK CFG"]
pub type LockW<'a, REG> = crate::BitWriter<'a, REG, Lock>;
impl<'a, REG> LockW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Configuration registers are open for writing"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lock::Dis)
    }
    #[doc = "Configuration registers are locked for writing"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lock::En)
    }
}
#[doc = "TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trmvlid {
    #[doc = "1: Valid"]
    Vlid = 1,
    #[doc = "0: Invalid"]
    Invlid = 0,
}
impl From<Trmvlid> for bool {
    #[inline(always)]
    fn from(variant: Trmvlid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TRMVLID` reader - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
pub type TrmvlidR = crate::BitReader<Trmvlid>;
impl TrmvlidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Trmvlid {
        match self.bits {
            true => Trmvlid::Vlid,
            false => Trmvlid::Invlid,
        }
    }
    #[doc = "Valid"]
    #[inline(always)]
    pub fn is_vlid(&self) -> bool {
        *self == Trmvlid::Vlid
    }
    #[doc = "Invalid"]
    #[inline(always)]
    pub fn is_invlid(&self) -> bool {
        *self == Trmvlid::Invlid
    }
}
#[doc = "Field `TRMVLID` writer - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
pub type TrmvlidW<'a, REG> = crate::BitWriter<'a, REG, Trmvlid>;
impl<'a, REG> TrmvlidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Valid"]
    #[inline(always)]
    pub fn vlid(self) -> &'a mut crate::W<REG> {
        self.variant(Trmvlid::Vlid)
    }
    #[doc = "Invalid"]
    #[inline(always)]
    pub fn invlid(self) -> &'a mut crate::W<REG> {
        self.variant(Trmvlid::Invlid)
    }
}
#[doc = "This bit is used to enable flash test mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attest {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Attest> for bool {
    #[inline(always)]
    fn from(variant: Attest) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATTEST` reader - This bit is used to enable flash test mode."]
pub type AttestR = crate::BitReader<Attest>;
impl AttestR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Attest {
        match self.bits {
            true => Attest::En,
            false => Attest::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Attest::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Attest::Dis
    }
}
#[doc = "Field `ATTEST` writer - This bit is used to enable flash test mode."]
pub type AttestW<'a, REG> = crate::BitWriter<'a, REG, Attest>;
impl<'a, REG> AttestW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Attest::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Attest::Dis)
    }
}
#[doc = "ROM Read Protection Disable\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rdprrom {
    #[doc = "1: Disable"]
    Dis = 1,
    #[doc = "0: Enable"]
    En = 0,
}
impl From<Rdprrom> for bool {
    #[inline(always)]
    fn from(variant: Rdprrom) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RDPRROM` reader - ROM Read Protection Disable"]
pub type RdprromR = crate::BitReader<Rdprrom>;
impl RdprromR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rdprrom {
        match self.bits {
            true => Rdprrom::Dis,
            false => Rdprrom::En,
        }
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rdprrom::Dis
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rdprrom::En
    }
}
#[doc = "Field `RDPRROM` writer - ROM Read Protection Disable"]
pub type RdprromW<'a, REG> = crate::BitWriter<'a, REG, Rdprrom>;
impl<'a, REG> RdprromW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rdprrom::Dis)
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rdprrom::En)
    }
}
#[doc = "Split Mode. The logical address space is split into two equal regions\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Splmode {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Splmode> for bool {
    #[inline(always)]
    fn from(variant: Splmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPLMODE` reader - Split Mode. The logical address space is split into two equal regions"]
pub type SplmodeR = crate::BitReader<Splmode>;
impl SplmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Splmode {
        match self.bits {
            true => Splmode::En,
            false => Splmode::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Splmode::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Splmode::Dis
    }
}
#[doc = "Field `SPLMODE` writer - Split Mode. The logical address space is split into two equal regions"]
pub type SplmodeW<'a, REG> = crate::BitWriter<'a, REG, Splmode>;
impl<'a, REG> SplmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Splmode::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Splmode::Dis)
    }
}
#[doc = "HSM Size. Number of 32KB blocks allocated to HSM\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hsmsz {
    #[doc = "7: 224KB"]
    Size224 = 7,
    #[doc = "6: 192KB"]
    Size192 = 6,
    #[doc = "5: 160KB"]
    Size160 = 5,
    #[doc = "4: 128KB"]
    Size128 = 4,
    #[doc = "3: 96KB"]
    Size96 = 3,
    #[doc = "2: 64KB"]
    Size64 = 2,
    #[doc = "1: 32KB"]
    Size32 = 1,
    #[doc = "0: No space allocated to HSM"]
    Size0 = 0,
}
impl From<Hsmsz> for u8 {
    #[inline(always)]
    fn from(variant: Hsmsz) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hsmsz {
    type Ux = u8;
}
impl crate::IsEnum for Hsmsz {}
#[doc = "Field `HSMSZ` reader - HSM Size. Number of 32KB blocks allocated to HSM"]
pub type HsmszR = crate::FieldReader<Hsmsz>;
impl HsmszR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hsmsz {
        match self.bits {
            7 => Hsmsz::Size224,
            6 => Hsmsz::Size192,
            5 => Hsmsz::Size160,
            4 => Hsmsz::Size128,
            3 => Hsmsz::Size96,
            2 => Hsmsz::Size64,
            1 => Hsmsz::Size32,
            0 => Hsmsz::Size0,
            _ => unreachable!(),
        }
    }
    #[doc = "224KB"]
    #[inline(always)]
    pub fn is_size_224(&self) -> bool {
        *self == Hsmsz::Size224
    }
    #[doc = "192KB"]
    #[inline(always)]
    pub fn is_size_192(&self) -> bool {
        *self == Hsmsz::Size192
    }
    #[doc = "160KB"]
    #[inline(always)]
    pub fn is_size_160(&self) -> bool {
        *self == Hsmsz::Size160
    }
    #[doc = "128KB"]
    #[inline(always)]
    pub fn is_size_128(&self) -> bool {
        *self == Hsmsz::Size128
    }
    #[doc = "96KB"]
    #[inline(always)]
    pub fn is_size_96(&self) -> bool {
        *self == Hsmsz::Size96
    }
    #[doc = "64KB"]
    #[inline(always)]
    pub fn is_size_64(&self) -> bool {
        *self == Hsmsz::Size64
    }
    #[doc = "32KB"]
    #[inline(always)]
    pub fn is_size_32(&self) -> bool {
        *self == Hsmsz::Size32
    }
    #[doc = "No space allocated to HSM"]
    #[inline(always)]
    pub fn is_size_0(&self) -> bool {
        *self == Hsmsz::Size0
    }
}
#[doc = "Field `HSMSZ` writer - HSM Size. Number of 32KB blocks allocated to HSM"]
pub type HsmszW<'a, REG> = crate::FieldWriter<'a, REG, 3, Hsmsz, crate::Safe>;
impl<'a, REG> HsmszW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "224KB"]
    #[inline(always)]
    pub fn size_224(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size224)
    }
    #[doc = "192KB"]
    #[inline(always)]
    pub fn size_192(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size192)
    }
    #[doc = "160KB"]
    #[inline(always)]
    pub fn size_160(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size160)
    }
    #[doc = "128KB"]
    #[inline(always)]
    pub fn size_128(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size128)
    }
    #[doc = "96KB"]
    #[inline(always)]
    pub fn size_96(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size96)
    }
    #[doc = "64KB"]
    #[inline(always)]
    pub fn size_64(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size64)
    }
    #[doc = "32KB"]
    #[inline(always)]
    pub fn size_32(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size32)
    }
    #[doc = "No space allocated to HSM"]
    #[inline(always)]
    pub fn size_0(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size0)
    }
}
impl R {
    #[doc = "Bit 0 - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 FLBLCK CFG"]
    #[inline(always)]
    pub fn lock(&self) -> LockR {
        LockR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
    #[inline(always)]
    pub fn trmvlid(&self) -> TrmvlidR {
        TrmvlidR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit is used to enable flash test mode."]
    #[inline(always)]
    pub fn attest(&self) -> AttestR {
        AttestR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - ROM Read Protection Disable"]
    #[inline(always)]
    pub fn rdprrom(&self) -> RdprromR {
        RdprromR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Split Mode. The logical address space is split into two equal regions"]
    #[inline(always)]
    pub fn splmode(&self) -> SplmodeR {
        SplmodeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:10 - HSM Size. Number of 32KB blocks allocated to HSM"]
    #[inline(always)]
    pub fn hsmsz(&self) -> HsmszR {
        HsmszR::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 FLBLCK CFG"]
    #[inline(always)]
    #[must_use]
    pub fn lock(&mut self) -> LockW<CfgSpec> {
        LockW::new(self, 0)
    }
    #[doc = "Bit 1 - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
    #[inline(always)]
    #[must_use]
    pub fn trmvlid(&mut self) -> TrmvlidW<CfgSpec> {
        TrmvlidW::new(self, 1)
    }
    #[doc = "Bit 2 - This bit is used to enable flash test mode."]
    #[inline(always)]
    #[must_use]
    pub fn attest(&mut self) -> AttestW<CfgSpec> {
        AttestW::new(self, 2)
    }
    #[doc = "Bit 3 - ROM Read Protection Disable"]
    #[inline(always)]
    #[must_use]
    pub fn rdprrom(&mut self) -> RdprromW<CfgSpec> {
        RdprromW::new(self, 3)
    }
    #[doc = "Bit 4 - Split Mode. The logical address space is split into two equal regions"]
    #[inline(always)]
    #[must_use]
    pub fn splmode(&mut self) -> SplmodeW<CfgSpec> {
        SplmodeW::new(self, 4)
    }
    #[doc = "Bits 8:10 - HSM Size. Number of 32KB blocks allocated to HSM"]
    #[inline(always)]
    #[must_use]
    pub fn hsmsz(&mut self) -> HsmszW<CfgSpec> {
        HsmszW::new(self, 8)
    }
}
#[doc = "Configuration Register. This register is used for VIMS configuration. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfgSpec;
impl crate::RegisterSpec for CfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg::R`](R) reader structure"]
impl crate::Readable for CfgSpec {}
#[doc = "`write(|w| ..)` method takes [`cfg::W`](W) writer structure"]
impl crate::Writable for CfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CFG to value 0x0309"]
impl crate::Resettable for CfgSpec {
    const RESET_VALUE: u32 = 0x0309;
}
