// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Holdsup",
    products: [
        .library(name: "Holdsup", targets: ["Holdsup"]),
        .library(name: "HoldsupTesting", targets: ["HoldsupTesting"]),
    ],
    targets: [.target(name: "Holdsup"), .target(name: "HoldsupTesting")]
)
