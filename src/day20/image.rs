use std::collections::HashSet;

type Pixel = (isize, isize);

pub(super) struct Image {
    pub times: usize,
    pub algo: Box<[bool]>,
    pub pixels: HashSet<Pixel>,
    pub borders: (Pixel, Pixel),
}

impl Image {
    fn enhance_pixel(&self, (px, py): Pixel, depth: usize) -> bool {
        let mut offset = 9;
        let mut value = 0;
        for i in -1..=1 {
            for j in -1..=1 {
                offset -= 1;
                let (x, y) = (px + i, py + j);
                let ((p, q), (r, s)) = self.borders;
                if x <= p || x >= q || y <= r || y >= s {
                    if self.algo[0] && (depth & 1 == 1) {
                        value += 1 << offset;
                    }
                } else if self.pixels.contains(&(x, y)) {
                    value += 1 << offset;
                }
            }
        }
        self.algo[value]
    }

    pub fn enhance_once(self, depth: usize) -> Image {
        let mut pixels = HashSet::<Pixel>::new();
        for i in self.borders.0 .0..=self.borders.0 .1 {
            for j in self.borders.1 .0..=self.borders.1 .1 {
                if self.enhance_pixel((i, j), depth) {
                    pixels.insert((i, j));
                }
            }
        }
        let ((p, q), (r, s)) = self.borders;
        Image {
            pixels,
            borders: ((p - 1, q + 1), (r - 1, s + 1)),
            ..self
        }
    }

    pub fn enhance(self) -> Image {
        let mut image = self;
        for i in 0..image.times {
            image = image.enhance_once(i);
        }
        image
    }
}

pub(super) fn read_image(mut reader: impl Iterator<Item = impl AsRef<str>>, times: usize) -> Image {
    let pixel_mapper = |ch: char| if ch == '.' { false } else { true };
    let algo: Box<_> = reader
        .next()
        .unwrap()
        .as_ref()
        .chars()
        .map(pixel_mapper)
        .collect();
    reader.next();

    if algo[0] && algo[511] {
        panic!("unstable algorithm")
    }

    let (mut h, mut w) = (0, 0);
    let mut pixels = HashSet::<Pixel>::new();
    for (i, line) in reader.enumerate() {
        h += 1;
        w = line.as_ref().len() as isize;
        for (j, ch) in line.as_ref().chars().enumerate() {
            if ch == '#' {
                let pos = (i as isize, j as isize);
                pixels.insert(pos);
            }
        }
    }
    Image {
        times,
        algo,
        pixels,
        borders: ((-1, h), (-1, w)),
    }
}
