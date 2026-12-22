from pathlib import Path
from PIL import Image
import numpy as np
from scipy.ndimage import gaussian_filter

def length(a):
    return sum(np.count_nonzero(np.diff(a >= 128, axis=i)) for i in (0, 1))

root = Path(__file__).resolve().parent
for name in ['tree_old', 'shrub']:
    for level in ['', '@fern']:
        old = root / '../../../assets/nature/vegetation' / f'{name}_0_normal{level}.png'
        new = root / f'{name}{level}.png'
        assert Image.open(old).size == Image.open(new).size
        for file in (old, new):
            a = np.array(Image.open(file).convert('RGBA'), float)[:, :, 3]
            assert a.max() > 200 and a.min() == 0
            print(file.name, round(length(a) / length(gaussian_filter(a, 1.5)), 3))
