#[doc = "Register `EVT0` reader"]
pub type R = crate::R<Evt0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pbeapi {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Pbeapi> for bool {
    #[inline(always)]
    fn from(variant: Pbeapi) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PBEAPI` reader - Internal. Only to be used through TI provided API."]
pub type PbeapiR = crate::BitReader<Pbeapi>;
impl PbeapiR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pbeapi {
        match self.bits {
            true => Pbeapi::One,
            false => Pbeapi::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Pbeapi::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Pbeapi::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Timer0> for bool {
    #[inline(always)]
    fn from(variant: Timer0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER0` reader - Internal. Only to be used through TI provided API."]
pub type Timer0R = crate::BitReader<Timer0>;
impl Timer0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timer0 {
        match self.bits {
            true => Timer0::One,
            false => Timer0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Timer0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Timer0::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Timer1> for bool {
    #[inline(always)]
    fn from(variant: Timer1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMER1` reader - Internal. Only to be used through TI provided API."]
pub type Timer1R = crate::BitReader<Timer1>;
impl Timer1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timer1 {
        match self.bits {
            true => Timer1::One,
            false => Timer1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Timer1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Timer1::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmcmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mdmcmd> for bool {
    #[inline(always)]
    fn from(variant: Mdmcmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMCMD` reader - Internal. Only to be used through TI provided API."]
pub type MdmcmdR = crate::BitReader<Mdmcmd>;
impl MdmcmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmcmd {
        match self.bits {
            true => Mdmcmd::One,
            false => Mdmcmd::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmcmd::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmcmd::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmdat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mdmdat> for bool {
    #[inline(always)]
    fn from(variant: Mdmdat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMDAT` reader - Internal. Only to be used through TI provided API."]
pub type MdmdatR = crate::BitReader<Mdmdat>;
impl MdmdatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmdat {
        match self.bits {
            true => Mdmdat::One,
            false => Mdmdat::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmdat::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmdat::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfecmd {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Rfecmd> for bool {
    #[inline(always)]
    fn from(variant: Rfecmd) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFECMD` reader - Internal. Only to be used through TI provided API."]
pub type RfecmdR = crate::BitReader<Rfecmd>;
impl RfecmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfecmd {
        match self.bits {
            true => Rfecmd::One,
            false => Rfecmd::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rfecmd::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rfecmd::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfedat {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Rfedat> for bool {
    #[inline(always)]
    fn from(variant: Rfedat) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEDAT` reader - Internal. Only to be used through TI provided API."]
pub type RfedatR = crate::BitReader<Rfedat>;
impl RfedatR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfedat {
        match self.bits {
            true => Rfedat::One,
            false => Rfedat::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rfedat::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rfedat::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfemsgbox {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Rfemsgbox> for bool {
    #[inline(always)]
    fn from(variant: Rfemsgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFEMSGBOX` reader - Internal. Only to be used through TI provided API."]
pub type RfemsgboxR = crate::BitReader<Rfemsgbox>;
impl RfemsgboxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rfemsgbox {
        match self.bits {
            true => Rfemsgbox::One,
            false => Rfemsgbox::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rfemsgbox::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rfemsgbox::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmmsgbox {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mdmmsgbox> for bool {
    #[inline(always)]
    fn from(variant: Mdmmsgbox) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMMSGBOX` reader - Internal. Only to be used through TI provided API."]
pub type MdmmsgboxR = crate::BitReader<Mdmmsgbox>;
impl MdmmsgboxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmmsgbox {
        match self.bits {
            true => Mdmmsgbox::One,
            false => Mdmmsgbox::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmmsgbox::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmmsgbox::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcmp0> for bool {
    #[inline(always)]
    fn from(variant: Systcmp0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP0` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp0R = crate::BitReader<Systcmp0>;
impl Systcmp0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp0 {
        match self.bits {
            true => Systcmp0::One,
            false => Systcmp0::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Systcmp0::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Systcmp0::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcmp1> for bool {
    #[inline(always)]
    fn from(variant: Systcmp1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP1` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp1R = crate::BitReader<Systcmp1>;
impl Systcmp1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp1 {
        match self.bits {
            true => Systcmp1::One,
            false => Systcmp1::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Systcmp1::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Systcmp1::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systcmp2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Systcmp2> for bool {
    #[inline(always)]
    fn from(variant: Systcmp2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYSTCMP2` reader - Internal. Only to be used through TI provided API."]
pub type Systcmp2R = crate::BitReader<Systcmp2>;
impl Systcmp2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Systcmp2 {
        match self.bits {
            true => Systcmp2::One,
            false => Systcmp2::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Systcmp2::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Systcmp2::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmfafull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mdmfafull> for bool {
    #[inline(always)]
    fn from(variant: Mdmfafull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMFAFULL` reader - Internal. Only to be used through TI provided API."]
pub type MdmfafullR = crate::BitReader<Mdmfafull>;
impl MdmfafullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmfafull {
        match self.bits {
            true => Mdmfafull::One,
            false => Mdmfafull::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmfafull::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmfafull::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoerr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Fifoerr> for bool {
    #[inline(always)]
    fn from(variant: Fifoerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOERR` reader - Internal. Only to be used through TI provided API."]
pub type FifoerrR = crate::BitReader<Fifoerr>;
impl FifoerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifoerr {
        match self.bits {
            true => Fifoerr::One,
            false => Fifoerr::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Fifoerr::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Fifoerr::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2rstop {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<S2rstop> for bool {
    #[inline(always)]
    fn from(variant: S2rstop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S2RSTOP` reader - Internal. Only to be used through TI provided API."]
pub type S2rstopR = crate::BitReader<S2rstop>;
impl S2rstopR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S2rstop {
        match self.bits {
            true => S2rstop::One,
            false => S2rstop::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == S2rstop::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == S2rstop::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmfaempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Mdmfaempty> for bool {
    #[inline(always)]
    fn from(variant: Mdmfaempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMFAEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type MdmfaemptyR = crate::BitReader<Mdmfaempty>;
impl MdmfaemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mdmfaempty {
        match self.bits {
            true => Mdmfaempty::One,
            false => Mdmfaempty::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Mdmfaempty::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Mdmfaempty::Zero
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbeapi(&self) -> PbeapiR {
        PbeapiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer0(&self) -> Timer0R {
        Timer0R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timer1(&self) -> Timer1R {
        Timer1R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmcmd(&self) -> MdmcmdR {
        MdmcmdR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmdat(&self) -> MdmdatR {
        MdmdatR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfecmd(&self) -> RfecmdR {
        RfecmdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfedat(&self) -> RfedatR {
        RfedatR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rfemsgbox(&self) -> RfemsgboxR {
        RfemsgboxR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmmsgbox(&self) -> MdmmsgboxR {
        MdmmsgboxR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp0(&self) -> Systcmp0R {
        Systcmp0R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp1(&self) -> Systcmp1R {
        Systcmp1R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn systcmp2(&self) -> Systcmp2R {
        Systcmp2R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmfafull(&self) -> MdmfafullR {
        MdmfafullR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifoerr(&self) -> FifoerrR {
        FifoerrR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s2rstop(&self) -> S2rstopR {
        S2rstopR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmfaempty(&self) -> MdmfaemptyR {
        MdmfaemptyR::new(((self.bits >> 15) & 1) != 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`evt0::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Evt0Spec;
impl crate::RegisterSpec for Evt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`evt0::R`](R) reader structure"]
impl crate::Readable for Evt0Spec {}
#[doc = "`reset()` method sets EVT0 to value 0"]
impl crate::Resettable for Evt0Spec {
    const RESET_VALUE: u32 = 0;
}
