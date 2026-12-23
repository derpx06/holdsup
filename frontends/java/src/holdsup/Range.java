package holdsup;

import java.lang.annotation.*;

/** The values of a whole number, or of the items of an array of them. Both ends are included. Without it, every value of the type is allowed. */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.PARAMETER)
public @interface Range {
  long min();
  long max();
}
