#[doc = "Register `LSEMODESRCA` reader"]
pub type R = crate::R<LsemodesrcaSpec>;
#[doc = "Register `LSEMODESRCA` writer"]
pub type W = crate::W<LsemodesrcaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Val {
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Unitcirc = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Conjvec = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Pushc = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Loadk = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Ifft = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Fft = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Diag = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Sym = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Herm = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Matrix = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Vector = 0,
}
impl From<Val> for u8 {
    #[inline(always)]
    fn from(variant: Val) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Val {
    type Ux = u8;
}
impl crate::IsEnum for Val {}
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<Val>;
impl ValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Val> {
        match self.bits {
            10 => Some(Val::Unitcirc),
            9 => Some(Val::Conjvec),
            8 => Some(Val::Pushc),
            7 => Some(Val::Loadk),
            6 => Some(Val::Ifft),
            5 => Some(Val::Fft),
            4 => Some(Val::Diag),
            3 => Some(Val::Sym),
            2 => Some(Val::Herm),
            1 => Some(Val::Matrix),
            0 => Some(Val::Vector),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_unitcirc(&self) -> bool {
        *self == Val::Unitcirc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_conjvec(&self) -> bool {
        *self == Val::Conjvec
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pushc(&self) -> bool {
        *self == Val::Pushc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_loadk(&self) -> bool {
        *self == Val::Loadk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ifft(&self) -> bool {
        *self == Val::Ifft
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fft(&self) -> bool {
        *self == Val::Fft
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_diag(&self) -> bool {
        *self == Val::Diag
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sym(&self) -> bool {
        *self == Val::Sym
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_herm(&self) -> bool {
        *self == Val::Herm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_matrix(&self) -> bool {
        *self == Val::Matrix
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vector(&self) -> bool {
        *self == Val::Vector
    }
}
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 4, Val>;
impl<'a, REG> ValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn unitcirc(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Unitcirc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn conjvec(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Conjvec)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pushc(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Pushc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn loadk(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Loadk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifft(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Ifft)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fft(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Fft)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn diag(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Diag)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sym(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Sym)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn herm(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Herm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn matrix(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Matrix)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vector(self) -> &'a mut crate::W<REG> {
        self.variant(Val::Vector)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<LsemodesrcaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemodesrca::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemodesrca::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsemodesrcaSpec;
impl crate::RegisterSpec for LsemodesrcaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsemodesrca::R`](R) reader structure"]
impl crate::Readable for LsemodesrcaSpec {}
#[doc = "`write(|w| ..)` method takes [`lsemodesrca::W`](W) writer structure"]
impl crate::Writable for LsemodesrcaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LSEMODESRCA to value 0"]
impl crate::Resettable for LsemodesrcaSpec {
    const RESET_VALUE: u32 = 0;
}
