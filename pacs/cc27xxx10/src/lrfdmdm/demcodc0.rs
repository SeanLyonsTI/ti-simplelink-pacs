#[doc = "Register `DEMCODC0` reader"]
pub type R = crate::R<Demcodc0Spec>;
#[doc = "Register `DEMCODC0` writer"]
pub type W = crate::W<Demcodc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Accen> for bool {
    #[inline(always)]
    fn from(variant: Accen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCEN` reader - Internal. Only to be used through TI provided API."]
pub type AccenR = crate::BitReader<Accen>;
impl AccenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accen {
        match self.bits {
            true => Accen::On,
            false => Accen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Accen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Accen::Off
    }
}
#[doc = "Field `ACCEN` writer - Internal. Only to be used through TI provided API."]
pub type AccenW<'a, REG> = crate::BitWriter<'a, REG, Accen>;
impl<'a, REG> AccenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Accen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Accperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Smpl512 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Smpl128 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Smpl32 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Smpl8 = 0,
}
impl From<Accperiod> for u8 {
    #[inline(always)]
    fn from(variant: Accperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Accperiod {
    type Ux = u8;
}
impl crate::IsEnum for Accperiod {}
#[doc = "Field `ACCPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type AccperiodR = crate::FieldReader<Accperiod>;
impl AccperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accperiod {
        match self.bits {
            3 => Accperiod::Smpl512,
            2 => Accperiod::Smpl128,
            1 => Accperiod::Smpl32,
            0 => Accperiod::Smpl8,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl512(&self) -> bool {
        *self == Accperiod::Smpl512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl128(&self) -> bool {
        *self == Accperiod::Smpl128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl32(&self) -> bool {
        *self == Accperiod::Smpl32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl8(&self) -> bool {
        *self == Accperiod::Smpl8
    }
}
#[doc = "Field `ACCPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type AccperiodW<'a, REG> = crate::FieldWriter<'a, REG, 2, Accperiod, crate::Safe>;
impl<'a, REG> AccperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl512(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl128(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl32(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl8(self) -> &'a mut crate::W<REG> {
        self.variant(Accperiod::Smpl8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cont = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Accmode> for bool {
    #[inline(always)]
    fn from(variant: Accmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACCMODE` reader - Internal. Only to be used through TI provided API."]
pub type AccmodeR = crate::BitReader<Accmode>;
impl AccmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Accmode {
        match self.bits {
            true => Accmode::Cont,
            false => Accmode::Single,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cont(&self) -> bool {
        *self == Accmode::Cont
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Accmode::Single
    }
}
#[doc = "Field `ACCMODE` writer - Internal. Only to be used through TI provided API."]
pub type AccmodeW<'a, REG> = crate::BitWriter<'a, REG, Accmode>;
impl<'a, REG> AccmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cont(self) -> &'a mut crate::W<REG> {
        self.variant(Accmode::Cont)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Accmode::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iiren {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Iiren> for bool {
    #[inline(always)]
    fn from(variant: Iiren) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IIREN` reader - Internal. Only to be used through TI provided API."]
pub type IirenR = crate::BitReader<Iiren>;
impl IirenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iiren {
        match self.bits {
            true => Iiren::On,
            false => Iiren::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Iiren::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Iiren::Off
    }
}
#[doc = "Field `IIREN` writer - Internal. Only to be used through TI provided API."]
pub type IirenW<'a, REG> = crate::BitWriter<'a, REG, Iiren>;
impl<'a, REG> IirenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Iiren::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Iiren::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Iirgain {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Div1024 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Div512 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Div256 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Div128 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div64 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div32 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div16 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Iirgain> for u8 {
    #[inline(always)]
    fn from(variant: Iirgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Iirgain {
    type Ux = u8;
}
impl crate::IsEnum for Iirgain {}
#[doc = "Field `IIRGAIN` reader - Internal. Only to be used through TI provided API."]
pub type IirgainR = crate::FieldReader<Iirgain>;
impl IirgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iirgain {
        match self.bits {
            7 => Iirgain::Div1024,
            6 => Iirgain::Div512,
            5 => Iirgain::Div256,
            4 => Iirgain::Div128,
            3 => Iirgain::Div64,
            2 => Iirgain::Div32,
            1 => Iirgain::Div16,
            0 => Iirgain::Off,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1024(&self) -> bool {
        *self == Iirgain::Div1024
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div512(&self) -> bool {
        *self == Iirgain::Div512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Iirgain::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Iirgain::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Iirgain::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Iirgain::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Iirgain::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Iirgain::Off
    }
}
#[doc = "Field `IIRGAIN` writer - Internal. Only to be used through TI provided API."]
pub type IirgainW<'a, REG> = crate::FieldWriter<'a, REG, 3, Iirgain, crate::Safe>;
impl<'a, REG> IirgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1024(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div1024)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div512(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Iirgain::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iiruseinitial {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Iiruseinitial> for bool {
    #[inline(always)]
    fn from(variant: Iiruseinitial) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IIRUSEINITIAL` reader - Internal. Only to be used through TI provided API."]
pub type IiruseinitialR = crate::BitReader<Iiruseinitial>;
impl IiruseinitialR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Iiruseinitial {
        match self.bits {
            true => Iiruseinitial::En,
            false => Iiruseinitial::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Iiruseinitial::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Iiruseinitial::Dis
    }
}
#[doc = "Field `IIRUSEINITIAL` writer - Internal. Only to be used through TI provided API."]
pub type IiruseinitialW<'a, REG> = crate::BitWriter<'a, REG, Iiruseinitial>;
impl<'a, REG> IiruseinitialW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Iiruseinitial::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Iiruseinitial::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Compsel {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Iir = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Acc = 2,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Manual = 0,
}
impl From<Compsel> for u8 {
    #[inline(always)]
    fn from(variant: Compsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Compsel {
    type Ux = u8;
}
impl crate::IsEnum for Compsel {}
#[doc = "Field `COMPSEL` reader - Internal. Only to be used through TI provided API."]
pub type CompselR = crate::FieldReader<Compsel>;
impl CompselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Compsel> {
        match self.bits {
            3 => Some(Compsel::Iir),
            2 => Some(Compsel::Acc),
            0 => Some(Compsel::Manual),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iir(&self) -> bool {
        *self == Compsel::Iir
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Compsel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_manual(&self) -> bool {
        *self == Compsel::Manual
    }
}
#[doc = "Field `COMPSEL` writer - Internal. Only to be used through TI provided API."]
pub type CompselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Compsel>;
impl<'a, REG> CompselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Iir)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn manual(self) -> &'a mut crate::W<REG> {
        self.variant(Compsel::Manual)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Iir = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Acc = 0,
}
impl From<Estsel> for bool {
    #[inline(always)]
    fn from(variant: Estsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ESTSEL` reader - Internal. Only to be used through TI provided API."]
pub type EstselR = crate::BitReader<Estsel>;
impl EstselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Estsel {
        match self.bits {
            true => Estsel::Iir,
            false => Estsel::Acc,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iir(&self) -> bool {
        *self == Estsel::Iir
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Estsel::Acc
    }
}
#[doc = "Field `ESTSEL` writer - Internal. Only to be used through TI provided API."]
pub type EstselW<'a, REG> = crate::BitWriter<'a, REG, Estsel>;
impl<'a, REG> EstselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(self) -> &'a mut crate::W<REG> {
        self.variant(Estsel::Iir)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Estsel::Acc)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accen(&self) -> AccenR {
        AccenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accperiod(&self) -> AccperiodR {
        AccperiodR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn accmode(&self) -> AccmodeR {
        AccmodeR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iiren(&self) -> IirenR {
        IirenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirgain(&self) -> IirgainR {
        IirgainR::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iiruseinitial(&self) -> IiruseinitialR {
        IiruseinitialR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn compsel(&self) -> CompselR {
        CompselR::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn estsel(&self) -> EstselR {
        EstselR::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accen(&mut self) -> AccenW<Demcodc0Spec> {
        AccenW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accperiod(&mut self) -> AccperiodW<Demcodc0Spec> {
        AccperiodW::new(self, 1)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn accmode(&mut self) -> AccmodeW<Demcodc0Spec> {
        AccmodeW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iiren(&mut self) -> IirenW<Demcodc0Spec> {
        IirenW::new(self, 4)
    }
    #[doc = "Bits 5:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iirgain(&mut self) -> IirgainW<Demcodc0Spec> {
        IirgainW::new(self, 5)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iiruseinitial(&mut self) -> IiruseinitialW<Demcodc0Spec> {
        IiruseinitialW::new(self, 8)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn compsel(&mut self) -> CompselW<Demcodc0Spec> {
        CompselW::new(self, 9)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn estsel(&mut self) -> EstselW<Demcodc0Spec> {
        EstselW::new(self, 11)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demcodc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demcodc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcodc0Spec;
impl crate::RegisterSpec for Demcodc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcodc0::R`](R) reader structure"]
impl crate::Readable for Demcodc0Spec {}
#[doc = "`write(|w| ..)` method takes [`demcodc0::W`](W) writer structure"]
impl crate::Writable for Demcodc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMCODC0 to value 0"]
impl crate::Resettable for Demcodc0Spec {
    const RESET_VALUE: u32 = 0;
}
