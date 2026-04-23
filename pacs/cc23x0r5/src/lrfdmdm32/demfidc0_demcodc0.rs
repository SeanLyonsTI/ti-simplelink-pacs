#[doc = "Register `DEMFIDC0_DEMCODC0` reader"]
pub type R = crate::R<Demfidc0Demcodc0Spec>;
#[doc = "Register `DEMFIDC0_DEMCODC0` writer"]
pub type W = crate::W<Demfidc0Demcodc0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demcodc0Accen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Demcodc0Accen> for bool {
    #[inline(always)]
    fn from(variant: Demcodc0Accen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMCODC0_ACCEN` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0AccenR = crate::BitReader<Demcodc0Accen>;
impl Demcodc0AccenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Accen {
        match self.bits {
            true => Demcodc0Accen::On,
            false => Demcodc0Accen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Demcodc0Accen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Demcodc0Accen::Off
    }
}
#[doc = "Field `DEMCODC0_ACCEN` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0AccenW<'a, REG> = crate::BitWriter<'a, REG, Demcodc0Accen>;
impl<'a, REG> Demcodc0AccenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demcodc0Accperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Smpl512 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Smpl128 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Smpl32 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Smpl8 = 0,
}
impl From<Demcodc0Accperiod> for u8 {
    #[inline(always)]
    fn from(variant: Demcodc0Accperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demcodc0Accperiod {
    type Ux = u8;
}
impl crate::IsEnum for Demcodc0Accperiod {}
#[doc = "Field `DEMCODC0_ACCPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0AccperiodR = crate::FieldReader<Demcodc0Accperiod>;
impl Demcodc0AccperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Accperiod {
        match self.bits {
            3 => Demcodc0Accperiod::Smpl512,
            2 => Demcodc0Accperiod::Smpl128,
            1 => Demcodc0Accperiod::Smpl32,
            0 => Demcodc0Accperiod::Smpl8,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl512(&self) -> bool {
        *self == Demcodc0Accperiod::Smpl512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl128(&self) -> bool {
        *self == Demcodc0Accperiod::Smpl128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl32(&self) -> bool {
        *self == Demcodc0Accperiod::Smpl32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl8(&self) -> bool {
        *self == Demcodc0Accperiod::Smpl8
    }
}
#[doc = "Field `DEMCODC0_ACCPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0AccperiodW<'a, REG> =
    crate::FieldWriter<'a, REG, 2, Demcodc0Accperiod, crate::Safe>;
impl<'a, REG> Demcodc0AccperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl512(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accperiod::Smpl512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl128(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accperiod::Smpl128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl32(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accperiod::Smpl32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl8(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accperiod::Smpl8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demcodc0Accmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cont = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Demcodc0Accmode> for bool {
    #[inline(always)]
    fn from(variant: Demcodc0Accmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMCODC0_ACCMODE` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0AccmodeR = crate::BitReader<Demcodc0Accmode>;
impl Demcodc0AccmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Accmode {
        match self.bits {
            true => Demcodc0Accmode::Cont,
            false => Demcodc0Accmode::Single,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cont(&self) -> bool {
        *self == Demcodc0Accmode::Cont
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Demcodc0Accmode::Single
    }
}
#[doc = "Field `DEMCODC0_ACCMODE` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0AccmodeW<'a, REG> = crate::BitWriter<'a, REG, Demcodc0Accmode>;
impl<'a, REG> Demcodc0AccmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cont(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accmode::Cont)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Accmode::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demcodc0Iiren {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Demcodc0Iiren> for bool {
    #[inline(always)]
    fn from(variant: Demcodc0Iiren) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMCODC0_IIREN` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0IirenR = crate::BitReader<Demcodc0Iiren>;
impl Demcodc0IirenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Iiren {
        match self.bits {
            true => Demcodc0Iiren::On,
            false => Demcodc0Iiren::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Demcodc0Iiren::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Demcodc0Iiren::Off
    }
}
#[doc = "Field `DEMCODC0_IIREN` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0IirenW<'a, REG> = crate::BitWriter<'a, REG, Demcodc0Iiren>;
impl<'a, REG> Demcodc0IirenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iiren::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iiren::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demcodc0Iirgain {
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
impl From<Demcodc0Iirgain> for u8 {
    #[inline(always)]
    fn from(variant: Demcodc0Iirgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demcodc0Iirgain {
    type Ux = u8;
}
impl crate::IsEnum for Demcodc0Iirgain {}
#[doc = "Field `DEMCODC0_IIRGAIN` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0IirgainR = crate::FieldReader<Demcodc0Iirgain>;
impl Demcodc0IirgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Iirgain {
        match self.bits {
            7 => Demcodc0Iirgain::Div1024,
            6 => Demcodc0Iirgain::Div512,
            5 => Demcodc0Iirgain::Div256,
            4 => Demcodc0Iirgain::Div128,
            3 => Demcodc0Iirgain::Div64,
            2 => Demcodc0Iirgain::Div32,
            1 => Demcodc0Iirgain::Div16,
            0 => Demcodc0Iirgain::Off,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div1024(&self) -> bool {
        *self == Demcodc0Iirgain::Div1024
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div512(&self) -> bool {
        *self == Demcodc0Iirgain::Div512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div256(&self) -> bool {
        *self == Demcodc0Iirgain::Div256
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div128(&self) -> bool {
        *self == Demcodc0Iirgain::Div128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Demcodc0Iirgain::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div32(&self) -> bool {
        *self == Demcodc0Iirgain::Div32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Demcodc0Iirgain::Div16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Demcodc0Iirgain::Off
    }
}
#[doc = "Field `DEMCODC0_IIRGAIN` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0IirgainW<'a, REG> = crate::FieldWriter<'a, REG, 3, Demcodc0Iirgain, crate::Safe>;
impl<'a, REG> Demcodc0IirgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div1024(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div1024)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div512(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div256(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div256)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div128(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div32(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Div16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iirgain::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demcodc0Iiruseinitial {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Demcodc0Iiruseinitial> for bool {
    #[inline(always)]
    fn from(variant: Demcodc0Iiruseinitial) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMCODC0_IIRUSEINITIAL` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0IiruseinitialR = crate::BitReader<Demcodc0Iiruseinitial>;
impl Demcodc0IiruseinitialR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Iiruseinitial {
        match self.bits {
            true => Demcodc0Iiruseinitial::En,
            false => Demcodc0Iiruseinitial::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Demcodc0Iiruseinitial::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Demcodc0Iiruseinitial::Dis
    }
}
#[doc = "Field `DEMCODC0_IIRUSEINITIAL` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0IiruseinitialW<'a, REG> = crate::BitWriter<'a, REG, Demcodc0Iiruseinitial>;
impl<'a, REG> Demcodc0IiruseinitialW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iiruseinitial::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Iiruseinitial::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demcodc0Compsel {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Iir = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Acc = 2,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Manual = 0,
}
impl From<Demcodc0Compsel> for u8 {
    #[inline(always)]
    fn from(variant: Demcodc0Compsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demcodc0Compsel {
    type Ux = u8;
}
impl crate::IsEnum for Demcodc0Compsel {}
#[doc = "Field `DEMCODC0_COMPSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0CompselR = crate::FieldReader<Demcodc0Compsel>;
impl Demcodc0CompselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demcodc0Compsel> {
        match self.bits {
            3 => Some(Demcodc0Compsel::Iir),
            2 => Some(Demcodc0Compsel::Acc),
            0 => Some(Demcodc0Compsel::Manual),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iir(&self) -> bool {
        *self == Demcodc0Compsel::Iir
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Demcodc0Compsel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_manual(&self) -> bool {
        *self == Demcodc0Compsel::Manual
    }
}
#[doc = "Field `DEMCODC0_COMPSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0CompselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demcodc0Compsel>;
impl<'a, REG> Demcodc0CompselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Compsel::Iir)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Compsel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn manual(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Compsel::Manual)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demcodc0Estsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Iir = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Acc = 0,
}
impl From<Demcodc0Estsel> for bool {
    #[inline(always)]
    fn from(variant: Demcodc0Estsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMCODC0_ESTSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demcodc0EstselR = crate::BitReader<Demcodc0Estsel>;
impl Demcodc0EstselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demcodc0Estsel {
        match self.bits {
            true => Demcodc0Estsel::Iir,
            false => Demcodc0Estsel::Acc,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_iir(&self) -> bool {
        *self == Demcodc0Estsel::Iir
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Demcodc0Estsel::Acc
    }
}
#[doc = "Field `DEMCODC0_ESTSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demcodc0EstselW<'a, REG> = crate::BitWriter<'a, REG, Demcodc0Estsel>;
impl<'a, REG> Demcodc0EstselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iir(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Estsel::Iir)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Demcodc0Estsel::Acc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demfidc0Accen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Demfidc0Accen> for bool {
    #[inline(always)]
    fn from(variant: Demfidc0Accen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMFIDC0_ACCEN` reader - Internal. Only to be used through TI provided API."]
pub type Demfidc0AccenR = crate::BitReader<Demfidc0Accen>;
impl Demfidc0AccenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demfidc0Accen {
        match self.bits {
            true => Demfidc0Accen::On,
            false => Demfidc0Accen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Demfidc0Accen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Demfidc0Accen::Off
    }
}
#[doc = "Field `DEMFIDC0_ACCEN` writer - Internal. Only to be used through TI provided API."]
pub type Demfidc0AccenW<'a, REG> = crate::BitWriter<'a, REG, Demfidc0Accen>;
impl<'a, REG> Demfidc0AccenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demfidc0Accmode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Cont = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Single = 0,
}
impl From<Demfidc0Accmode> for bool {
    #[inline(always)]
    fn from(variant: Demfidc0Accmode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DEMFIDC0_ACCMODE` reader - Internal. Only to be used through TI provided API."]
pub type Demfidc0AccmodeR = crate::BitReader<Demfidc0Accmode>;
impl Demfidc0AccmodeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demfidc0Accmode {
        match self.bits {
            true => Demfidc0Accmode::Cont,
            false => Demfidc0Accmode::Single,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_cont(&self) -> bool {
        *self == Demfidc0Accmode::Cont
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == Demfidc0Accmode::Single
    }
}
#[doc = "Field `DEMFIDC0_ACCMODE` writer - Internal. Only to be used through TI provided API."]
pub type Demfidc0AccmodeW<'a, REG> = crate::BitWriter<'a, REG, Demfidc0Accmode>;
impl<'a, REG> Demfidc0AccmodeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cont(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accmode::Cont)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn single(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accmode::Single)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfidc0Accperiod {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Smpl512 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Smpl128 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Smpl32 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Smpl8 = 0,
}
impl From<Demfidc0Accperiod> for u8 {
    #[inline(always)]
    fn from(variant: Demfidc0Accperiod) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfidc0Accperiod {
    type Ux = u8;
}
impl crate::IsEnum for Demfidc0Accperiod {}
#[doc = "Field `DEMFIDC0_ACCPERIOD` reader - Internal. Only to be used through TI provided API."]
pub type Demfidc0AccperiodR = crate::FieldReader<Demfidc0Accperiod>;
impl Demfidc0AccperiodR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Demfidc0Accperiod {
        match self.bits {
            3 => Demfidc0Accperiod::Smpl512,
            2 => Demfidc0Accperiod::Smpl128,
            1 => Demfidc0Accperiod::Smpl32,
            0 => Demfidc0Accperiod::Smpl8,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl512(&self) -> bool {
        *self == Demfidc0Accperiod::Smpl512
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl128(&self) -> bool {
        *self == Demfidc0Accperiod::Smpl128
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl32(&self) -> bool {
        *self == Demfidc0Accperiod::Smpl32
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_smpl8(&self) -> bool {
        *self == Demfidc0Accperiod::Smpl8
    }
}
#[doc = "Field `DEMFIDC0_ACCPERIOD` writer - Internal. Only to be used through TI provided API."]
pub type Demfidc0AccperiodW<'a, REG> =
    crate::FieldWriter<'a, REG, 2, Demfidc0Accperiod, crate::Safe>;
impl<'a, REG> Demfidc0AccperiodW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl512(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accperiod::Smpl512)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl128(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accperiod::Smpl128)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl32(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accperiod::Smpl32)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn smpl8(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Accperiod::Smpl8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Demfidc0Compsel {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Acc = 2,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Manual = 0,
}
impl From<Demfidc0Compsel> for u8 {
    #[inline(always)]
    fn from(variant: Demfidc0Compsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Demfidc0Compsel {
    type Ux = u8;
}
impl crate::IsEnum for Demfidc0Compsel {}
#[doc = "Field `DEMFIDC0_COMPSEL` reader - Internal. Only to be used through TI provided API."]
pub type Demfidc0CompselR = crate::FieldReader<Demfidc0Compsel>;
impl Demfidc0CompselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Demfidc0Compsel> {
        match self.bits {
            2 => Some(Demfidc0Compsel::Acc),
            0 => Some(Demfidc0Compsel::Manual),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_acc(&self) -> bool {
        *self == Demfidc0Compsel::Acc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_manual(&self) -> bool {
        *self == Demfidc0Compsel::Manual
    }
}
#[doc = "Field `DEMFIDC0_COMPSEL` writer - Internal. Only to be used through TI provided API."]
pub type Demfidc0CompselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Demfidc0Compsel>;
impl<'a, REG> Demfidc0CompselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acc(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Compsel::Acc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn manual(self) -> &'a mut crate::W<REG> {
        self.variant(Demfidc0Compsel::Manual)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_accen(&self) -> Demcodc0AccenR {
        Demcodc0AccenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_accperiod(&self) -> Demcodc0AccperiodR {
        Demcodc0AccperiodR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_accmode(&self) -> Demcodc0AccmodeR {
        Demcodc0AccmodeR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_iiren(&self) -> Demcodc0IirenR {
        Demcodc0IirenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_iirgain(&self) -> Demcodc0IirgainR {
        Demcodc0IirgainR::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_iiruseinitial(&self) -> Demcodc0IiruseinitialR {
        Demcodc0IiruseinitialR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_compsel(&self) -> Demcodc0CompselR {
        Demcodc0CompselR::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcodc0_estsel(&self) -> Demcodc0EstselR {
        Demcodc0EstselR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfidc0_accen(&self) -> Demfidc0AccenR {
        Demfidc0AccenR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfidc0_accmode(&self) -> Demfidc0AccmodeR {
        Demfidc0AccmodeR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfidc0_accperiod(&self) -> Demfidc0AccperiodR {
        Demfidc0AccperiodR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demfidc0_compsel(&self) -> Demfidc0CompselR {
        Demfidc0CompselR::new(((self.bits >> 20) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_accen(&mut self) -> Demcodc0AccenW<Demfidc0Demcodc0Spec> {
        Demcodc0AccenW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_accperiod(&mut self) -> Demcodc0AccperiodW<Demfidc0Demcodc0Spec> {
        Demcodc0AccperiodW::new(self, 1)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_accmode(&mut self) -> Demcodc0AccmodeW<Demfidc0Demcodc0Spec> {
        Demcodc0AccmodeW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_iiren(&mut self) -> Demcodc0IirenW<Demfidc0Demcodc0Spec> {
        Demcodc0IirenW::new(self, 4)
    }
    #[doc = "Bits 5:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_iirgain(&mut self) -> Demcodc0IirgainW<Demfidc0Demcodc0Spec> {
        Demcodc0IirgainW::new(self, 5)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_iiruseinitial(&mut self) -> Demcodc0IiruseinitialW<Demfidc0Demcodc0Spec> {
        Demcodc0IiruseinitialW::new(self, 8)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_compsel(&mut self) -> Demcodc0CompselW<Demfidc0Demcodc0Spec> {
        Demcodc0CompselW::new(self, 9)
    }
    #[doc = "Bit 11 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demcodc0_estsel(&mut self) -> Demcodc0EstselW<Demfidc0Demcodc0Spec> {
        Demcodc0EstselW::new(self, 11)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfidc0_accen(&mut self) -> Demfidc0AccenW<Demfidc0Demcodc0Spec> {
        Demfidc0AccenW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfidc0_accmode(&mut self) -> Demfidc0AccmodeW<Demfidc0Demcodc0Spec> {
        Demfidc0AccmodeW::new(self, 17)
    }
    #[doc = "Bits 18:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfidc0_accperiod(&mut self) -> Demfidc0AccperiodW<Demfidc0Demcodc0Spec> {
        Demfidc0AccperiodW::new(self, 18)
    }
    #[doc = "Bits 20:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn demfidc0_compsel(&mut self) -> Demfidc0CompselW<Demfidc0Demcodc0Spec> {
        Demfidc0CompselW::new(self, 20)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`demfidc0_demcodc0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`demfidc0_demcodc0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfidc0Demcodc0Spec;
impl crate::RegisterSpec for Demfidc0Demcodc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfidc0_demcodc0::R`](R) reader structure"]
impl crate::Readable for Demfidc0Demcodc0Spec {}
#[doc = "`write(|w| ..)` method takes [`demfidc0_demcodc0::W`](W) writer structure"]
impl crate::Writable for Demfidc0Demcodc0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DEMFIDC0_DEMCODC0 to value 0"]
impl crate::Resettable for Demfidc0Demcodc0Spec {
    const RESET_VALUE: u32 = 0;
}
