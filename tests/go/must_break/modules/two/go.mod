module example.com/two

go 1.24

require (
	example.com/lib v0.0.0
	example.com/rate v0.0.0
)

replace (
	example.com/lib => ../lib
	example.com/rate => ../rate2
)
