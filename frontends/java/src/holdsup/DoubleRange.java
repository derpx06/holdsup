package holdsup;

import java.lang.annotation.*;

/** Finite doubles between two bounds, both included. Without it, every double is allowed, also NaN and infinities. */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.PARAMETER)
public @interface DoubleRange {
  double min();
  double max();
}
