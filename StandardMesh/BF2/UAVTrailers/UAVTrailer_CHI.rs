subshader "UAVTrailer_CHI_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/BF2/UAVTrailers/aircontroltower_chi_c";
}

subshader "UAVTrailer_CHI_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	transparent true;
	twosided true;
	envmap true;
	alphaTestRef 0.4;
	texture "texture/BF2/Vehicles/us_vehicleglass_c";
}

