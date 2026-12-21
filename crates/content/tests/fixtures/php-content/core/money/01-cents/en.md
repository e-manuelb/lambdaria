+++
title = "Cents"
npc = "Treasurer Rita"
hello = ["Let us count money in cents."]
after = "Now no cent gets lost."
+++

# Adding in cents

- Integer sums lose no cents.

## Total.java

```java
public class Total {
    public static void main(String[] args) {
        System.out.println(150 + 275);
    }
}
```

```output
425
```

```php name=total.php
<?php

declare(strict_types=1);

$total = 150 + 275;
echo $total, PHP_EOL;
```

```output
425
```
