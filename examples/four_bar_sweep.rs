use linkagex::{Assembly, FourBar, LinkageError};

fn main() -> Result<(), LinkageError> {
    let linkage = FourBar::new(3.0, 0.5, 3.0, 0.5)?;
    let angles = [30.0_f64, 90.0, 150.0].map(f64::to_radians);

    for (angle, pose) in angles.iter().zip(linkage.sweep(&angles, Assembly::Left)) {
        let [x, y] = pose?.rocker_tip;
        assert!((x - (3.0 + 0.5 * angle.cos())).abs() < 1e-12);
        assert!((y - 0.5 * angle.sin()).abs() < 1e-12);
        println!(
            "Crank {:4.0}° -> rocker tip ({x:.3}, {y:.3}) m",
            angle.to_degrees()
        );
    }
    Ok(())
}
